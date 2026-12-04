// Simple pseudo-random generator for WebAssembly to completely avoid getrandom dependency issues

pub struct SimpleRng {
    state: u32,
}

impl SimpleRng {
    pub fn new() -> Self {
        let seed = 123456789;
        Self { state: seed }
    }

    pub fn next_u32(&mut self) -> u32 {
        // Linear Congruential Generator (LCG)
        self.state = self.state.wrapping_mul(1664525).wrapping_add(1013904223);
        self.state
    }

    pub fn gen_range(&mut self, min: usize, max: usize) -> usize {
        if min >= max {
            return min;
        }
        let val = self.next_u32() as usize;
        min + (val % (max - min))
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        let len = slice.len();
        if len <= 1 {
            return;
        }
        for i in (1..len).rev() {
            let j = self.gen_range(0, i + 1);
            slice.swap(i, j);
        }
    }
}
