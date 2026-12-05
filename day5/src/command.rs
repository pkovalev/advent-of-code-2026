pub enum Command {
    Append(char),
    Multiply(usize),
    Divide(usize),
    Replace(char, char),
    Oct,
    Backspace,
}

impl Command {
    pub fn new(input: &String) -> Command {
        match input {
            s if s.eq("[bksp]") => Command::Backspace,
            s if s.eq("[oct]") => Command::Oct,
            s if s.starts_with("[*") => Command::Multiply(s[2..3].parse().unwrap()),
            s if s.starts_with("[/") => Command::Divide(s[2..3].parse().unwrap()),
            s if s.contains("->") => {
                Command::Replace(s[1..2].parse().unwrap(), s[4..5].parse().unwrap())
            }
            s if s.len() == 3 => Command::Append(s[1..2].parse().unwrap()),
            _ => panic!("Incorrect value"),
        }
    }

    pub fn apply(&self, input: &String) -> String {
        match self {
            Command::Backspace => {
                if input.len() == 1 {
                    "0".to_string()
                } else {
                    input[0..input.len() - 1].to_string()
                }
            }
            Command::Oct => format!("{:o}", input.parse::<usize>().unwrap()).to_string(),
            Command::Append(x) => {
                if input.eq("0") {
                    x.to_string()
                } else {
                    let mut ret = input.clone();
                    ret.push(*x);
                    ret
                }
            }
            Command::Multiply(x) => {
                let res = input.parse::<usize>().unwrap() * *x;
                res.to_string()
            }
            Command::Divide(x) => {
                let res = input.parse::<usize>().unwrap() / *x;
                res.to_string()
            }
            Command::Replace(x, y) => input.replace(*x, &*y.to_string()),
        }
    }
}
