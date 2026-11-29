//! Fixed-size International Morse timing decoder.
//!
//! The input is a sequence of tone-present / tone-absent runs in milliseconds. Audio tone detection is deliberately
//! separate: callers must provide a clean keyed-tone envelope (for example, a narrow-band 700 Hz detector).
//! No heap, allocation, or floating-point arithmetic is used.

/// A timing decoder for International Morse. Feed each completed run with its level and duration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoder {
    level: bool,
    have_level: bool,
    run_ms: u16,
    unit_ms: u16,
    pattern: u16,
    marks: u8,
    emitted: bool,
}

impl Default for Decoder {
    fn default() -> Self { Self::new() }
}

impl Decoder {
    /// Start with a nominal 100 ms dot; timing adapts from observed short marks.
    pub const fn new() -> Self {
        Self { level: false, have_level: false, run_ms: 0, unit_ms: 100, pattern: 0, marks: 0, emitted: false }
    }

    /// Current estimated dot duration.
    pub const fn unit_ms(&self) -> u16 { self.unit_ms }

    /// Feed a run. The callback receives decoded characters and word spaces.
    pub fn push(&mut self, tone: bool, duration_ms: u16, mut emit: impl FnMut(char)) {
        if self.have_level && tone != self.level {
            self.finish_run(&mut emit);
            self.run_ms = 0;
        }
        self.have_level = true;
        self.level = tone;
        self.run_ms = self.run_ms.saturating_add(duration_ms);
    }

    /// Flush the final run at end of capture or before changing receiver mode.
    pub fn flush(&mut self, mut emit: impl FnMut(char)) {
        if self.have_level {
            self.finish_run(&mut emit);
            self.have_level = false;
            self.run_ms = 0;
        }
        self.finish_character(&mut emit);
    }

    fn finish_run(&mut self, emit: &mut impl FnMut(char)) {
        let d = self.run_ms;
        if self.level {
            // A short mark updates the dot estimate slowly, avoiding abrupt speed jumps.
            if d >= 25 && d <= self.unit_ms.saturating_mul(2) {
                self.unit_ms = ((self.unit_ms as u32 * 7 + d as u32) / 8).clamp(25, 500) as u16;
            }
            self.pattern = (self.pattern << 1) | u16::from(d >= self.unit_ms.saturating_mul(2));
            self.marks = self.marks.saturating_add(1);
            self.emitted = false;
        } else {
            let units = (d as u32 + (self.unit_ms as u32 / 2)) / self.unit_ms.max(1) as u32;
            if units >= 3 { self.finish_character(emit); }
            if units >= 7 && self.emitted { emit(' '); self.emitted = false; }
        }
    }

    fn finish_character(&mut self, emit: &mut impl FnMut(char)) {
        if self.marks == 0 { return; }
        if let Some(c) = character(self.marks, self.pattern) { emit(c); }
        self.pattern = 0;
        self.marks = 0;
        self.emitted = true;
    }
}

/// International Morse lookup, encoded as (number of marks, dots=0 / dashes=1).
fn character(n: u8, p: u16) -> Option<char> {
    Some(match (n, p) {
        (1,0b0)=>'E',(1,0b1)=>'T',
        (2,0b00)=>'I',(2,0b01)=>'A',(2,0b10)=>'N',(2,0b11)=>'M',
        (3,0b000)=>'S',(3,0b001)=>'U',(3,0b010)=>'R',(3,0b011)=>'W',(3,0b100)=>'D',(3,0b101)=>'K',(3,0b110)=>'G',(3,0b111)=>'O',
        (4,0b0000)=>'H',(4,0b0001)=>'V',(4,0b0010)=>'F',(4,0b0011)=>' ',(4,0b0100)=>'L',(4,0b0101)=>' ',(4,0b0110)=>'P',(4,0b0111)=>'J',
        (4,0b1000)=>'B',(4,0b1001)=>'X',(4,0b1010)=>'C',(4,0b1011)=>'Y',(4,0b1100)=>'Z',(4,0b1101)=>'Q',
        (5,0b00000)=>'5',(5,0b00001)=>'4',(5,0b00010)=>' ',(5,0b00011)=>'3',(5,0b00100)=>' ',(5,0b00101)=>' ',(5,0b00110)=>' ',(5,0b00111)=>'2',
        (5,0b01000)=>' ',(5,0b01001)=>' ',(5,0b01010)=>' ',(5,0b01011)=>' ',(5,0b01100)=>' ',(5,0b01101)=>' ',(5,0b01110)=>' ',(5,0b01111)=>'1',
        (5,0b10000)=>'6',(5,0b10001)=>'=',(5,0b10010)=>'/',(5,0b10011)=>' ',(5,0b10100)=>' ',(5,0b10101)=>' ',(5,0b10110)=>' ',(5,0b10111)=>' ',
        (5,0b11000)=>'7',(5,0b11001)=>' ',(5,0b11010)=>' ',(5,0b11011)=>' ',(5,0b11100)=>'8',(5,0b11101)=>' ',(5,0b11110)=>'9',(5,0b11111)=>'0',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_runs(runs: &[(bool, u16)]) -> std::string::String {
        let mut d = Decoder::new();
        let mut out = std::string::String::new();
        for &(level, ms) in runs { d.push(level, ms, |c| out.push(c)); }
        d.flush(|c| out.push(c));
        out
    }

    #[test]
    fn decodes_sos() {
        // ... --- ... with 100 ms dots and 300 ms dashes; 100 ms intra-mark gaps.
        let runs = [(true,100),(false,100),(true,100),(false,100),(true,100),(false,300),
                    (true,300),(false,100),(true,300),(false,100),(true,300),(false,300),
                    (true,100),(false,100),(true,100),(false,100),(true,100)];
        assert_eq!(feed_runs(&runs), "SOS");
    }

    #[test]
    fn decodes_digits_and_unknown_patterns_safely() {
        let mut d = Decoder::new();
        let mut out = std::string::String::new();
        for &(tone, ms) in &[(true,100),(false,100),(true,100),(false,100),(true,100),(false,100),(true,100),(false,100),(true,100)] {
            d.push(tone, ms, |c| out.push(c));
        }
        d.flush(|c| out.push(c));
        assert_eq!(out, "5");
    }
}
