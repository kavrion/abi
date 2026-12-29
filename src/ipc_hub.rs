//! Bounded native handle and channel state machine.
//!
//! Pure, dependency-free reference state for the KNA-1 native dispatcher:
//! generation-checked handles, rights attenuation, bounded fixed-size channel
//! queues, timer state, bounded VM mapping metadata and channel/timer
//! readiness events. There are no locks, allocations or user-memory accesses
//! here; the kernel wraps an [`IpcHub`] in its own lock and validates all user
//! pointers before calling these methods.

use crate::handle::{Handle, HandleInfo, ObjectKind, Rights};
pub use crate::ipc::ClosedTarget;
use crate::ipc::{
    ChannelFlags, ChannelLimits, ChannelState, EventMask, EventRecord, TimerFlags, TimerSpec,
    TimerState,
};
pub use crate::ipc::{HubMessage, MAX_MESSAGE_BYTES, MAX_MESSAGES_PER_QUEUE, MAX_QUEUE_BYTES};
use crate::memory::{
    MAX_VM_OBJECT_SIZE, VM_PAGE_SIZE, VmMapFlags, VmMapRequest, VmMappingTable, VmProtection,
    validate_vm_range,
};
use crate::{KvError, KvResult};

/// Fixed handle table capacity for the minimal KNA-1 runtime.
pub const MAX_HANDLES: usize = 32;
/// Maximum simultaneously allocated channel pairs.
pub const MAX_CHANNELS: usize = 4;
/// Maximum simultaneously allocated timer objects.
pub const MAX_TIMERS: usize = 8;
/// Maximum simultaneously tracked VM mappings.
pub const MAX_MAPPINGS: usize = crate::memory::MAX_VM_MAPPINGS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ObjectTarget {
    None,
    ChannelEndpoint { channel: u8, side: u8 },
    VmObject { size: u64, flags: u32 },
    Mapping,
    File { slot: u16, fd: u16 },
    Directory { slot: u16, fd: u16 },
    Timer { timer: u8 },
}

#[derive(Clone, Copy)]
struct HandleSlot {
    generation: u32,
    owner: u64,
    rights: Rights,
    target: ObjectTarget,
    active: bool,
}

impl HandleSlot {
    const EMPTY: Self = Self {
        generation: 0,
        owner: 0,
        rights: Rights::NONE,
        target: ObjectTarget::None,
        active: false,
    };
}

/// File descriptor identity behind a KNA `File`/`Directory` handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FsHandle {
    /// Kernel process slot owning the internal descriptor table.
    pub slot: u16,
    /// Internal descriptor number; never exposed as a KNA handle.
    pub fd: u16,
    /// Whether the handle names a directory.
    pub directory: bool,
    /// Effective rights carried by the handle.
    pub rights: Rights,
}

/// Bounded handle, channel, timer and VM mapping table.
pub struct IpcHub {
    handles: [HandleSlot; MAX_HANDLES],
    channels: [ChannelState; MAX_CHANNELS],
    timers: [TimerState; MAX_TIMERS],
    mappings: VmMappingTable,
}

impl Default for IpcHub {
    fn default() -> Self {
        Self::new()
    }
}

impl IpcHub {
    /// Empty hub.
    pub const fn new() -> Self {
        Self {
            handles: [HandleSlot::EMPTY; MAX_HANDLES],
            channels: [ChannelState::EMPTY; MAX_CHANNELS],
            timers: [TimerState::EMPTY; MAX_TIMERS],
            mappings: VmMappingTable::new(),
        }
    }

    /// Default limits for a channel pair when no explicit limits are given.
    pub const fn default_channel_limits() -> ChannelLimits {
        ChannelLimits {
            max_messages: MAX_MESSAGES_PER_QUEUE,
            max_bytes: MAX_QUEUE_BYTES,
        }
    }

    fn find_handle(&self, owner: u64, handle: Handle) -> Option<usize> {
        if handle.is_null() {
            return None;
        }
        let index = usize::try_from(handle.index()).ok()?;
        let slot = self.handles.get(index)?;
        if !slot.active || slot.owner != owner || slot.generation != handle.generation() {
            return None;
        }
        Some(index)
    }

    fn alloc_handle(&mut self, owner: u64, rights: Rights, target: ObjectTarget) -> Option<Handle> {
        let index = self.handles.iter().position(|slot| !slot.active)?;
        let generation = if self.handles[index].generation == 0 {
            1
        } else {
            self.handles[index].generation
        };
        self.handles[index] = HandleSlot {
            generation,
            owner,
            rights,
            target,
            active: true,
        };
        Some(Handle::new(index as u32, generation))
    }

    fn bump_generation(&mut self, index: usize) {
        let slot = &mut self.handles[index];
        slot.generation = if slot.generation == u32::MAX {
            1
        } else {
            slot.generation.wrapping_add(1)
        };
    }

    fn target_has_other(&self, index: usize) -> bool {
        let target = self.handles[index].target;
        self.handles
            .iter()
            .enumerate()
            .any(|(other, slot)| other != index && slot.active && slot.target == target)
    }

    /// Create a bidirectional channel pair owned by `owner`.
    pub fn create_channel(
        &mut self,
        owner: u64,
        limits: ChannelLimits,
    ) -> KvResult<(Handle, Handle)> {
        if limits.max_messages == 0
            || limits.max_messages > MAX_MESSAGES_PER_QUEUE
            || limits.max_bytes == 0
            || limits.max_bytes > MAX_QUEUE_BYTES
        {
            return Err(KvError::InvalidArgument);
        }
        let channel_index = self
            .channels
            .iter()
            .position(|channel| !channel.active)
            .ok_or(KvError::NoMemory)?;
        let rights = Rights::READ | Rights::WRITE | Rights::WAIT | Rights::TRANSFER;
        let first = self
            .alloc_handle(
                owner,
                rights,
                ObjectTarget::ChannelEndpoint {
                    channel: channel_index as u8,
                    side: 0,
                },
            )
            .ok_or(KvError::NoMemory)?;
        let Some(second) = self.alloc_handle(
            owner,
            rights,
            ObjectTarget::ChannelEndpoint {
                channel: channel_index as u8,
                side: 1,
            },
        ) else {
            let first_index = first.index() as usize;
            self.handles[first_index].active = false;
            self.bump_generation(first_index);
            return Err(KvError::NoMemory);
        };
        self.channels[channel_index] = ChannelState {
            active: true,
            open: 0b11,
            max_messages: limits.max_messages as u8,
            max_bytes: limits.max_bytes,
            endpoint_refs: [1, 1],
            a_to_b: crate::ipc::MessageQueue::EMPTY,
            b_to_a: crate::ipc::MessageQueue::EMPTY,
        };
        Ok((first, second))
    }

    /// Close `handle`; frees the slot and releases its channel endpoint.
    pub fn close(&mut self, owner: u64, handle: Handle) -> KvResult<()> {
        self.close_detailed(owner, handle).map(|_| ())
    }

    /// Close `handle` and report any kernel-side resource that must be freed.
    pub fn close_detailed(&mut self, owner: u64, handle: Handle) -> KvResult<ClosedTarget> {
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let target = self.handles[index].target;
        let last = !self.target_has_other(index);
        self.handles[index].active = false;
        self.handles[index].rights = Rights::NONE;
        self.handles[index].target = ObjectTarget::None;
        self.bump_generation(index);
        match target {
            ObjectTarget::ChannelEndpoint { channel, side } => {
                if let Some(state) = self.channels.get_mut(usize::from(channel)) {
                    let side_index = usize::from(side & 1);
                    state.endpoint_refs[side_index] =
                        state.endpoint_refs[side_index].saturating_sub(1);
                    if state.endpoint_refs[side_index] == 0 {
                        state.open &= !(1 << (side & 1));
                    }
                    if state.open == 0 {
                        *state = ChannelState::EMPTY;
                    }
                }
                Ok(ClosedTarget::Channel)
            }
            ObjectTarget::Timer { timer } => {
                if last && let Some(state) = self.timers.get_mut(usize::from(timer)) {
                    *state = TimerState::EMPTY;
                }
                Ok(ClosedTarget::None)
            }
            ObjectTarget::File { slot, fd } | ObjectTarget::Directory { slot, fd } if last => {
                Ok(ClosedTarget::Fd { slot, fd })
            }
            _ => Ok(ClosedTarget::None),
        }
    }

    /// Close every handle owned by `owner`.
    pub fn release_owner(&mut self, owner: u64) {
        for index in 0..MAX_HANDLES {
            let slot = self.handles[index];
            if slot.active && slot.owner == owner {
                let handle = Handle::new(index as u32, slot.generation);
                let _ = self.close_detailed(owner, handle);
            }
        }
        self.mappings.release_owner(owner);
    }

    /// Close every handle owned by `owner`, collecting external release targets.
    pub fn release_owner_targets(&mut self, owner: u64, out: &mut [ClosedTarget]) -> usize {
        let mut count = 0;
        for index in 0..MAX_HANDLES {
            let slot = self.handles[index];
            if slot.active && slot.owner == owner {
                let handle = Handle::new(index as u32, slot.generation);
                if let Ok(target) = self.close_detailed(owner, handle)
                    && target != ClosedTarget::None
                    && count < out.len()
                {
                    out[count] = target;
                    count += 1;
                }
            }
        }
        self.mappings.release_owner(owner);
        count
    }

    /// Duplicate `handle` with attenuated `requested` rights.
    pub fn dup(&mut self, owner: u64, handle: Handle, requested: Rights) -> KvResult<Handle> {
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let source = self.handles[index];
        let rights = if requested.bits() == 0 {
            source.rights
        } else {
            if requested.bits() & !Rights::ALL.bits() != 0 || !requested.is_subset_of(source.rights)
            {
                return Err(KvError::InvalidArgument);
            }
            requested
        };
        if let ObjectTarget::ChannelEndpoint { channel, side } = source.target {
            let Some(state) = self.channels.get_mut(usize::from(channel)) else {
                return Err(KvError::BadHandle);
            };
            let side_index = usize::from(side & 1);
            let Some(next) = state.endpoint_refs[side_index].checked_add(1) else {
                return Err(KvError::Busy);
            };
            state.endpoint_refs[side_index] = next;
        }
        match self.alloc_handle(owner, rights, source.target) {
            Some(new_handle) => Ok(new_handle),
            None => {
                if let ObjectTarget::ChannelEndpoint { channel, side } = source.target
                    && let Some(state) = self.channels.get_mut(usize::from(channel))
                {
                    let side_index = usize::from(side & 1);
                    state.endpoint_refs[side_index] =
                        state.endpoint_refs[side_index].saturating_sub(1);
                }
                Err(KvError::NoMemory)
            }
        }
    }

    /// Query the object kind and effective rights of `handle`.
    pub fn info(&self, owner: u64, handle: Handle) -> KvResult<HandleInfo> {
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let slot = self.handles[index];
        let kind = match slot.target {
            ObjectTarget::ChannelEndpoint { .. } => ObjectKind::Channel,
            ObjectTarget::VmObject { .. } => ObjectKind::VmObject,
            ObjectTarget::Mapping => ObjectKind::Mapping,
            ObjectTarget::File { .. } => ObjectKind::File,
            ObjectTarget::Directory { .. } => ObjectKind::Directory,
            ObjectTarget::Timer { .. } => ObjectKind::Timer,
            ObjectTarget::None => return Err(KvError::BadHandle),
        };
        Ok(HandleInfo::new(handle, kind, slot.rights))
    }

    /// Enqueue one bounded message on a channel endpoint.
    pub fn send(
        &mut self,
        owner: u64,
        handle: Handle,
        payload: &[u8],
        flags: ChannelFlags,
    ) -> KvResult<()> {
        validate_channel_flags(flags)?;
        if flags.bits() & (ChannelFlags::HANDLES.bits() | ChannelFlags::CLOSE.bits()) != 0 {
            return Err(KvError::NotSupported);
        }
        if payload.len() > MAX_MESSAGE_BYTES {
            return Err(KvError::MessageTooLong);
        }
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let slot = self.handles[index];
        if !slot.rights.contains(Rights::WRITE) {
            return Err(KvError::PermissionDenied);
        }
        let ObjectTarget::ChannelEndpoint { channel, side } = slot.target else {
            return Err(KvError::InvalidArgument);
        };
        let side = side & 1;
        let Some(state) = self.channels.get_mut(usize::from(channel)) else {
            return Err(KvError::BadHandle);
        };
        if !state.active {
            return Err(KvError::BadHandle);
        }
        if !state.side_open(side ^ 1) {
            return Err(KvError::BrokenPipe);
        }
        if payload.len() > state.max_bytes as usize {
            return Err(KvError::MessageTooLong);
        }
        let max_messages = state.max_messages;
        let max_bytes = state.max_bytes;
        let queue = state.queue_to(side);
        if !queue.can_push(max_messages, max_bytes, payload.len()) {
            return Err(KvError::WouldBlock);
        }
        if !queue.push(payload) {
            return Err(KvError::MessageTooLong);
        }
        Ok(())
    }

    /// Dequeue one bounded message from a channel endpoint.
    pub fn recv(
        &mut self,
        owner: u64,
        handle: Handle,
        capacity: usize,
        flags: ChannelFlags,
    ) -> KvResult<HubMessage> {
        validate_channel_flags(flags)?;
        if flags.bits() & (ChannelFlags::HANDLES.bits() | ChannelFlags::CLOSE.bits()) != 0 {
            return Err(KvError::NotSupported);
        }
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let slot = self.handles[index];
        if !slot.rights.contains(Rights::READ) {
            return Err(KvError::PermissionDenied);
        }
        let ObjectTarget::ChannelEndpoint { channel, side } = slot.target else {
            return Err(KvError::InvalidArgument);
        };
        let side = side & 1;
        let Some(state) = self.channels.get_mut(usize::from(channel)) else {
            return Err(KvError::BadHandle);
        };
        if !state.active {
            return Err(KvError::BadHandle);
        }
        let peer_open = state.side_open(side ^ 1);
        let queue = state.queue_from(side);
        let Some(front_len) = queue.front_len() else {
            return Err(if peer_open {
                KvError::WouldBlock
            } else {
                KvError::BrokenPipe
            });
        };
        if front_len > capacity {
            return Err(KvError::RangeError);
        }
        queue.pop().ok_or(KvError::WouldBlock)
    }

    /// Readiness events for `handle` filtered by `mask` at monotonic time
    /// `now_ns`.
    pub fn ready_events_at(
        &mut self,
        owner: u64,
        handle: Handle,
        mask: EventMask,
        now_ns: u64,
    ) -> KvResult<Option<EventRecord>> {
        if mask.bits() == 0 || mask.bits() & !EventMask::ALL.bits() != 0 {
            return Err(KvError::InvalidArgument);
        }
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let slot = self.handles[index];
        match slot.target {
            ObjectTarget::ChannelEndpoint { channel, side } => {
                if !slot.rights.contains(Rights::WAIT) {
                    return Err(KvError::PermissionDenied);
                }
                let side = side & 1;
                let Some(state) = self.channels.get_mut(usize::from(channel)) else {
                    return Err(KvError::BadHandle);
                };
                if !state.active {
                    return Err(KvError::BadHandle);
                }
                let mut ready = EventMask::NONE;
                let incoming = if side == 0 {
                    &state.b_to_a
                } else {
                    &state.a_to_b
                };
                let outgoing = if side == 0 {
                    &state.a_to_b
                } else {
                    &state.b_to_a
                };
                if !incoming.is_empty() {
                    ready = ready | EventMask::READABLE;
                }
                if !state.side_open(side ^ 1) {
                    ready = ready | EventMask::CLOSED;
                } else if outgoing.can_push(state.max_messages, state.max_bytes, 0) {
                    ready = ready | EventMask::WRITABLE;
                }
                let events = EventMask(ready.bits() & mask.bits());
                if events.bits() == 0 {
                    Ok(None)
                } else {
                    Ok(Some(EventRecord {
                        handle,
                        events,
                        reserved: 0,
                    }))
                }
            }
            ObjectTarget::Timer { timer } => {
                if !slot.rights.contains(Rights::WAIT) {
                    return Err(KvError::PermissionDenied);
                }
                let Some(state) = self.timers.get_mut(usize::from(timer)) else {
                    return Err(KvError::BadHandle);
                };
                if !state.active {
                    return Err(KvError::BadHandle);
                }
                state.poll(now_ns);
                if !state.pending {
                    return Ok(None);
                }
                let events = EventMask::TIMER & mask;
                if events.bits() == 0 {
                    return Ok(None);
                }
                state.pending = false;
                Ok(Some(EventRecord {
                    handle,
                    events,
                    reserved: 0,
                }))
            }
            _ => Err(KvError::InvalidArgument),
        }
    }

    /// Readiness events for `handle` at monotonic time zero (channel tests).
    pub fn ready_events(
        &mut self,
        owner: u64,
        handle: Handle,
        mask: EventMask,
    ) -> KvResult<Option<EventRecord>> {
        self.ready_events_at(owner, handle, mask, 0)
    }

    /// Create a bounded `VmObject` handle of `size` bytes.
    pub fn create_vm(&mut self, owner: u64, size: u64, flags: VmMapFlags) -> KvResult<Handle> {
        flags.validate()?;
        if size == 0 || !size.is_multiple_of(VM_PAGE_SIZE) || size > MAX_VM_OBJECT_SIZE {
            return Err(KvError::InvalidArgument);
        }
        if flags.bits() & !VmMapFlags::CREATE_ALLOWED.bits() != 0 {
            return Err(KvError::NotSupported);
        }
        let rights = Rights::READ | Rights::WRITE | Rights::EXEC | Rights::MAP | Rights::ADMIN;
        self.alloc_handle(
            owner,
            rights,
            ObjectTarget::VmObject {
                size,
                flags: flags.bits(),
            },
        )
        .ok_or(KvError::NoMemory)
    }

    /// Validate `VM_MAP` arguments against the caller's VmObject handle.
    pub fn plan_vm_map(
        &self,
        owner: u64,
        handle: Handle,
        address: u64,
        length: u64,
        protection: VmProtection,
        flags: VmMapFlags,
    ) -> KvResult<VmMapRequest> {
        protection.validate()?;
        flags.validate()?;
        if flags.bits() & !VmMapFlags::MAP_ALLOWED.bits() != 0 {
            return Err(KvError::NotSupported);
        }
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let slot = self.handles[index];
        let ObjectTarget::VmObject { size, .. } = slot.target else {
            return Err(KvError::InvalidArgument);
        };
        if !slot.rights.contains(Rights::MAP) {
            return Err(KvError::PermissionDenied);
        }
        let allowed = VmProtection::from_rights(slot.rights);
        if !protection.is_subset_of(allowed) {
            return Err(KvError::PermissionDenied);
        }
        if length == 0 || !length.is_multiple_of(VM_PAGE_SIZE) || length > size {
            return Err(KvError::InvalidArgument);
        }
        if flags.contains(VmMapFlags::FIXED) {
            let end = validate_vm_range(address, length)?;
            if self.mappings.overlaps(owner, address, end) {
                return Err(KvError::AlreadyExists);
            }
        } else if address != 0 {
            return Err(KvError::InvalidArgument);
        }
        Ok(VmMapRequest {
            address,
            length,
            protection,
            flags,
            allowed,
        })
    }

    /// Record a successfully mapped range and optionally create its handle.
    pub fn commit_vm_mapping(
        &mut self,
        owner: u64,
        request: VmMapRequest,
        mapped_address: u64,
        make_handle: bool,
    ) -> KvResult<Option<Handle>> {
        if !self.mappings.can_insert() {
            return Err(KvError::NoMemory);
        }
        let handle = if make_handle {
            let rights = Rights::MAP | Rights(u64::from(request.protection.bits()));
            Some(
                self.alloc_handle(owner, rights, ObjectTarget::Mapping)
                    .ok_or(KvError::NoMemory)?,
            )
        } else {
            None
        };
        if let Err(error) = self.mappings.insert(owner, request, mapped_address) {
            if let Some(handle) = handle {
                let _ = self.close(owner, handle);
            }
            return Err(error);
        }
        Ok(handle)
    }

    /// Validate `VM_UNMAP` arguments against tracked mappings.
    pub fn validate_vm_unmap(&self, owner: u64, address: u64, length: u64) -> KvResult<()> {
        let _ = validate_vm_range(address, length)?;
        self.mappings.validate(owner, address, length)
    }

    /// Forget a mapping after the service successfully unmapped it.
    pub fn finish_vm_unmap(&mut self, owner: u64, address: u64, length: u64) -> KvResult<()> {
        self.mappings.remove(owner, address, length)
    }

    /// Validate `VM_PROTECT` arguments against tracked mappings and W^X.
    pub fn validate_vm_protect(
        &self,
        owner: u64,
        address: u64,
        length: u64,
        protection: VmProtection,
    ) -> KvResult<()> {
        protection.validate()?;
        let _ = validate_vm_range(address, length)?;
        self.mappings
            .validate_protect(owner, address, length, protection)
    }

    /// Update tracked protection after the service changed it.
    pub fn finish_vm_protect(
        &mut self,
        owner: u64,
        address: u64,
        length: u64,
        protection: VmProtection,
    ) -> KvResult<()> {
        self.mappings.protect(owner, address, length, protection)
    }

    /// Create a disarmed timer handle owned by `owner`.
    pub fn create_timer(&mut self, owner: u64) -> KvResult<Handle> {
        let index = self
            .timers
            .iter()
            .position(|timer| !timer.active)
            .ok_or(KvError::NoMemory)?;
        self.timers[index].reset();
        let rights = Rights::READ | Rights::WRITE | Rights::WAIT;
        match self.alloc_handle(owner, rights, ObjectTarget::Timer { timer: index as u8 }) {
            Some(handle) => Ok(handle),
            None => {
                self.timers[index] = TimerState::EMPTY;
                Err(KvError::NoMemory)
            }
        }
    }

    /// Arm, rearm or disarm a timer from a validated [`TimerSpec`].
    pub fn timer_set(
        &mut self,
        owner: u64,
        handle: Handle,
        spec: TimerSpec,
        now_ns: u64,
    ) -> KvResult<()> {
        spec.validate()?;
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let slot = self.handles[index];
        if !slot.rights.contains(Rights::WRITE) {
            return Err(KvError::PermissionDenied);
        }
        let ObjectTarget::Timer { timer } = slot.target else {
            return Err(KvError::InvalidArgument);
        };
        let state = self
            .timers
            .get_mut(usize::from(timer))
            .ok_or(KvError::BadHandle)?;
        if !state.active {
            return Err(KvError::BadHandle);
        }
        if spec.is_disarm() {
            state.disarm();
            return Ok(());
        }
        let interval = spec.interval_nanos()?;
        let deadline = if spec.flags.contains(TimerFlags::IMMEDIATE) {
            now_ns
        } else if spec.flags.contains(TimerFlags::ABSOLUTE) {
            spec.deadline_nanos()?
        } else {
            let delay = spec.deadline_nanos()?;
            now_ns.checked_add(delay).ok_or(KvError::Overflow)?
        };
        state.arm(deadline, interval);
        Ok(())
    }

    /// Register a `File` or `Directory` handle referencing an internal fd.
    pub fn create_fd_handle(
        &mut self,
        owner: u64,
        slot: u16,
        fd: u16,
        directory: bool,
        rights: Rights,
    ) -> KvResult<Handle> {
        if rights.bits() == 0 {
            return Err(KvError::InvalidArgument);
        }
        let target = if directory {
            ObjectTarget::Directory { slot, fd }
        } else {
            ObjectTarget::File { slot, fd }
        };
        self.alloc_handle(owner, rights, target)
            .ok_or(KvError::NoMemory)
    }

    /// Resolve a `File`/`Directory` handle to its internal descriptor.
    pub fn fs_handle(&self, owner: u64, handle: Handle) -> KvResult<FsHandle> {
        let index = self.find_handle(owner, handle).ok_or(KvError::BadHandle)?;
        let entry = self.handles[index];
        match entry.target {
            ObjectTarget::File { slot, fd } => Ok(FsHandle {
                slot,
                fd,
                directory: false,
                rights: entry.rights,
            }),
            ObjectTarget::Directory { slot, fd } => Ok(FsHandle {
                slot,
                fd,
                directory: true,
                rights: entry.rights,
            }),
            _ => Err(KvError::InvalidArgument),
        }
    }
}

fn validate_channel_flags(flags: ChannelFlags) -> KvResult<()> {
    if flags.bits() & !ChannelFlags::ALL.bits() != 0 {
        Err(KvError::InvalidArgument)
    } else {
        Ok(())
    }
}
