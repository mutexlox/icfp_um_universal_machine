use anyhow::{Result, bail};
use bitfield::bitfield;
use std::collections::VecDeque;
use std::io::Read;
use std::{env, fs, path};

fn read_program(path: &path::Path) -> Result<Vec<u32>> {
    let contents = fs::read(path)?;
    let (chunks, []) = contents.as_chunks::<4>() else {
        bail!(
            "Invalid number of bytes {} is not a multiple of 4",
            contents.len()
        );
    };
    Ok(chunks
        .iter()
        .map(|bytes: &[u8; 4]| u32::from_be_bytes(*bytes))
        .collect())
}

#[derive(Debug)]
enum Operator {
    CMov = 0,
    ArrayIndex = 1,
    ArrayAmend = 2,
    Add = 3,
    Mul = 4,
    Div = 5,
    Nand = 6,
    Halt = 7,
    Alloc = 8,
    Abandon = 9,
    Output = 10,
    Input = 11,
    LoadProgram = 12,
    Orthography = 13,
}

impl From<u8> for Operator {
    fn from(value: u8) -> Self {
        match value {
            0 => Operator::CMov,
            1 => Operator::ArrayIndex,
            2 => Operator::ArrayAmend,
            3 => Operator::Add,
            4 => Operator::Mul,
            5 => Operator::Div,
            6 => Operator::Nand,
            7 => Operator::Halt,
            8 => Operator::Alloc,
            9 => Operator::Abandon,
            10 => Operator::Output,
            11 => Operator::Input,
            12 => Operator::LoadProgram,
            13 => Operator::Orthography,
            _ => panic!("Unknown operator {}", value),
        }
    }
}

bitfield! {
    pub struct Instruction(u32);
    impl Debug;
    u8, into usize, c, _: 2, 0;
    u8, into usize, b, _: 5, 3;
    u8, into usize, a, _: 8, 6;
    value_orthography, _: 24, 0;
    u8, into usize, a_orthog, _: 27, 25;
    u8, into Operator, operator, _: 31, 28;
}

#[derive(Debug)]
struct UniversalMachine {
    program: Vec<u32>,
    finger: usize,
    registers: [u32; 8],
    memory: Vec<Vec<u32>>,
    // List of free entries, if any, within `memory`
    free_list: VecDeque<usize>,
}

impl UniversalMachine {
    fn new(program: Vec<u32>) -> UniversalMachine {
        UniversalMachine {
            program,
            finger: 0,
            registers: [0; 8],
            memory: Vec::new(),
            free_list: VecDeque::new(),
        }
    }

    // Return true iff operation should continue
    fn step(&mut self) -> bool {
        let inst = Instruction(*self.program.get(self.finger).unwrap());
        println!("{:?}", inst);
        println!("{:?}", self.registers);
        println!("{:?}", self.finger);
        match inst.operator() {
            Operator::CMov => {
                if self.registers[inst.c()] != 0 {
                    self.registers[inst.a()] = self.registers[inst.b()]
                }
            }
            Operator::ArrayIndex => {
                self.registers[inst.a()] = if inst.b() == 0 {
                    self.program[self.registers[inst.c()] as usize]
                } else {
                    self.memory[inst.b() - 1][self.registers[inst.c()] as usize]
                }
            }
            Operator::ArrayAmend => {
                if inst.b() == 0 {
                    self.program[inst.b()] = self.registers[inst.c()]
                } else {
                    self.memory[inst.a() - 1][inst.b()] = self.registers[inst.c()]
                }
            }
            Operator::Add => {
                self.registers[inst.a()] =
                    self.registers[inst.b()].wrapping_add(self.registers[inst.c()])
            }
            Operator::Mul => {
                self.registers[inst.a()] =
                    self.registers[inst.b()].wrapping_mul(self.registers[inst.c()])
            }
            Operator::Div => {
                self.registers[inst.a()] = self.registers[inst.b()] / self.registers[inst.c()]
            }
            Operator::Nand => {
                self.registers[inst.a()] = !(self.registers[inst.b()] & self.registers[inst.c()])
            }
            Operator::Halt => return false,
            Operator::Alloc => {
                if let Some(index) = self.free_list.pop_front() {
                    self.memory[index] = vec![0; self.registers[inst.c()] as usize];
                    self.registers[inst.b()] = (index + 1) as u32;
                } else {
                    self.memory.push(vec![0; self.registers[inst.c()] as usize]);
                    self.registers[inst.b()] = self.memory.len() as u32;
                }
            }
            Operator::Abandon => {
                let c = self.registers[inst.c()] as usize;
                if c == 0 {
                    panic!("Cannot abandon program array");
                }
                self.memory[c - 1].clear();
                self.free_list.push_back(c - 1);
            }
            Operator::Output => {
                assert!(self.registers[inst.c()] < 256);
                print!("{}", self.registers[inst.c()] as u8 as char);
            }
            Operator::Input => {
                let mut input = [0u8];
                std::io::stdin()
                    .read(&mut input)
                    .expect("Failed to read input");
                self.registers[inst.c()] = match input[0] {
                    0 => u32::MAX,
                    n => n.into(),
                };
            }
            Operator::LoadProgram => {
                let b = self.registers[inst.b()] as usize;
                if b != 0 {
                    self.program = self.memory[b - 1].clone();
                }
                self.finger = self.registers[inst.c()] as usize;
                return true;
            }
            Operator::Orthography => self.registers[inst.a_orthog()] = inst.value_orthography(),
        }
        self.finger += 1;
        true
    }

    fn run(&mut self) {
        while self.step() {}
    }
}

fn main() {
    let program_path = env::args().nth(1).expect("need path to program");
    let program = read_program(&path::Path::new(&program_path)).expect("failed to read program");
    let mut um = UniversalMachine::new(program);
    um.run();
}
