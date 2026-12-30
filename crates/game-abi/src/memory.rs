//! Fast paths of the guest memory and of the block accounting.
//!
//! Any address strictly below `mem_fast_lim` is RDRAM (0x00000000..0x01FFFFFF): a single comparison, then direct
//! access to the array. Everything else (I/O, GS registers, scratchpad, probes) goes to the engine.

use crate::Ctx;

impl Ctx {
    #[inline]
    pub fn rb(&self, a: u32) -> u8 {
        if a < self.mem_fast_lim {
            return self.ram[a as usize];
        }
        unsafe { (self.ops.rb_slow)(self, a) }
    }

    #[inline]
    pub fn rh(&self, a: u32) -> u16 {
        if a < self.mem_fast_lim {
            let i = a as usize;
            let s = &self.ram[i..i + 2];
            return u16::from_le_bytes([s[0], s[1]]);
        }
        unsafe { (self.ops.rh_slow)(self, a) }
    }

    #[inline]
    pub fn rw(&self, a: u32) -> u32 {
        let v = if a < self.mem_fast_lim {
            let i = a as usize;
            let s = &self.ram[i..i + 4];
            u32::from_le_bytes([s[0], s[1], s[2], s[3]])
        } else {
            unsafe { (self.ops.rw_slow)(self, a) }
        };
        #[cfg(feature = "probes")]
        unsafe { (self.ops.probe_read32)(self, a, v) };
        v
    }

    #[inline]
    pub fn rd(&self, a: u32) -> u64 {
        if a < self.mem_fast_lim {
            let i = a as usize;
            let s = &self.ram[i..i + 8];
            return u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]);
        }
        unsafe { (self.ops.rd_slow)(self, a) }
    }

    /// 128-bit read. The R5900 ignores the 4 low bits of the address (LQ,
    /// LQC2, SQ, SQC2 and DMA): the access is always aligned on 16 bytes.
    #[inline]
    pub fn rq(&self, a: u32) -> u128 {
        let a = a & !0xF;
        if a < self.mem_fast_lim {
            let i = a as usize;
            let s = &self.ram[i..i + 16];
            return u128::from_le_bytes(<[u8; 16]>::try_from(s).unwrap());
        }
        let mut v = 0;
        unsafe { (self.ops.rq_slow)(self, a, &mut v) };
        v
    }

    #[inline]
    pub fn wb(&mut self, a: u32, v: u8) {
        if a < self.mem_fast_lim {
            self.ram[a as usize] = v;
            return;
        }
        unsafe { (self.ops.wb_slow)(self, a, v) }
    }

    #[inline]
    pub fn wh(&mut self, a: u32, v: u16) {
        if a < self.mem_fast_lim {
            let i = a as usize;
            self.ram[i..i + 2].copy_from_slice(&v.to_le_bytes());
            return;
        }
        unsafe { (self.ops.wh_slow)(self, a, v) }
    }

    #[inline]
    pub fn ww(&mut self, a: u32, v: u32) {
        #[cfg(feature = "probes")]
        unsafe { (self.ops.probe_write32)(self, a, v) };
        if a < self.mem_fast_lim {
            let i = a as usize;
            self.ram[i..i + 4].copy_from_slice(&v.to_le_bytes());
            return;
        }
        unsafe { (self.ops.ww_slow)(self, a, v) }
    }

    #[inline]
    pub fn wd(&mut self, a: u32, v: u64) {
        if a < self.mem_fast_lim {
            let i = a as usize;
            self.ram[i..i + 8].copy_from_slice(&v.to_le_bytes());
            return;
        }
        unsafe { (self.ops.wd_slow)(self, a, v) }
    }

    /// 128-bit write, aligned on 16 bytes like `rq`.
    #[inline]
    pub fn wq(&mut self, a: u32, v: u128) {
        let a = a & !0xF;
        if a < self.mem_fast_lim {
            let i = a as usize;
            self.ram[i..i + 16].copy_from_slice(&v.to_le_bytes());
            return;
        }
        unsafe { (self.ops.wq_slow)(self, a, &v) }
    }

    /// FFX_EE5: PCs that have an effect in the engine's block accounting when a CD read is
    /// pending (`cd_read_done`): delivery of the read end at 0x163710 and mcboot fix at 0x132a60.
    #[inline(always)]
    pub fn pc_special_cd(&self, pc: u32) -> bool {
        self.cd_read_done && (pc == 0x0016_3710 || pc == 0x0013_2a60)
    }

    /// "Boundaries" variant emitted by ps2-emit (point 2): a single tick
    /// at function entries, backward-arc targets and preemption PCs.
    /// `n` is the number of basic blocks crossed since the previous tick
    /// (their counter is emitted by the generator), which keeps the
    /// `steps_left` budget consumption exactly at one block per tick.
    #[inline(always)]
    pub fn tick_front(&mut self, pc: u32, n: u32) -> bool {
        self.pc = pc;
        // Slow path (simulated VBlank, spread VIF1, trace, HLE, EE counters): the n
        // passages per block are replayed, so all the functional effects are the same.
        // 0x2df8f0 = sceMcSync, 0x2dded8 = scePadPortOpen (HLE).
        if !self.tick_fast || pc == 0x002d_f8f0 || pc == 0x002d_ded8 || self.pc_special_cd(pc)
            || self.steps_left < n as u64
            || (self.vbl_guard > 0 && self.vbl_guard_blocks + n as u64 >= self.vbl_guard)
        {
            return unsafe { (self.ops.tick_front_slow)(self, pc, n) };
        }
        if self.vbl_guard > 0 {
            self.vbl_guard_blocks += n as u64;
        }
        self.steps_left -= n as u64;
        true
    }
}
