pub enum BfInstruction {
    IncrementPtr,
    DecrementPtr,
    IncrementData,
    DecrementData,
    Output,
    Input,
    LoopStart,
    LoopEnd,
}

pub struct BfState<'a, const M: usize> {
    pub mem: [i8; M],
    pub mem_ptr: usize,
    pub prog: Option<&'a [BfInstruction]>,
    pub prog_ptr: usize,
}

impl<'a, const M: usize> BfState<'a, M> {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn new_with_program(program: &'a[BfInstruction]) -> Self {
        Self {
            prog: Some(program),
            ..Default::default()
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn load_program(&mut self, program: &'a[BfInstruction]) {
        self.prog = Some(program)
    }

    pub fn get_data(&self) -> i8 {
        self.mem[self.mem_ptr]
    }

    pub fn run(&mut self) {
        let Some(prog) = self.prog else { return; };

        while let Some(instruction) = prog.get(self.prog_ptr) {
            match *instruction {
                BfInstruction::IncrementPtr => self.mem_ptr += 1,
                BfInstruction::DecrementPtr => self.mem_ptr -= 1,
                BfInstruction::IncrementData => self.mem[self.mem_ptr] +=1,
                BfInstruction::DecrementData => self.mem[self.mem_ptr] -=1,
                BfInstruction::Output => print!("{}", self.get_data() as u8 as char),
                BfInstruction::Input => {}
                BfInstruction::LoopStart => {}
                BfInstruction::LoopEnd => {}
            }
        }
    }
}

impl<'a, const M: usize> Default for BfState<'a, M> {
    fn default() -> Self {
        Self {
            mem: [0; M],
            mem_ptr: 0,
            prog: None,
            prog_ptr: 0,
        }
    }
}