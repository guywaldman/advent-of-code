type Scalar = u8;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MicrowaveDisplay(pub Vec<char>);

impl Default for MicrowaveDisplay {
    fn default() -> Self {
        Self(vec!['0'])
    }
}

impl MicrowaveDisplay {
    pub fn apply(&mut self, button: &Button) {
        match button {
            Button::Append(value) => self.0.push(char::from(b'0' + *value)),
            Button::Mul(value) => {
                let number: usize = self.0.iter().collect::<String>().parse().unwrap_or(0);
                self.0 = number.wrapping_mul(usize::from(*value)).to_string().chars().collect();
            }
            Button::Div(value) => {
                let number: usize = self.0.iter().collect::<String>().parse().unwrap_or(0);
                self.0 = (number / usize::from(*value)).to_string().chars().collect();
            }
            Button::Replace(from, to) => {
                self.0 = self
                    .0
                    .iter()
                    .map(|&c| if c == char::from(b'0' + *from) { char::from(b'0' + *to) } else { c })
                    .collect()
            }
            Button::Oct => {
                let num = self.0.iter().collect::<String>().parse::<usize>().unwrap_or(0);
                self.0 = format!("{num:o}").chars().collect();
            }
            Button::Bksp => {
                // TODO: Clean up
                if self.0.len() > 1 {
                    self.0.pop();
                } else if self.0[0] != '0' {
                    self.0[0] = '0'
                }
            }
        }

        // Prune leading 0
        if self.0.len() > 1 && self.0[0] == '0' {
            self.0.remove(0);
        }
    }

    pub fn display(&self) -> usize {
        self.0.iter().collect::<String>().parse().unwrap_or(0)
    }
}

#[derive(Debug)]
pub enum Button {
    Append(Scalar),
    Mul(Scalar),
    Div(Scalar),
    Replace(Scalar, Scalar),
    Oct,
    Bksp,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        // e.g., "[9]", "[*9]", "[/2]", "[1->9]", "[oct]", "[bksp]"
        let value = value.trim_matches(['[', ']']);
        match value {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ => {
                if let Some((left, right)) = value.split_once("->") {
                    Button::Replace(left.parse().expect("invalid value"), right.parse().expect("invalid value"))
                } else if let Some(value) = value.strip_prefix('*') {
                    Button::Mul(value.parse().expect("invalid value"))
                } else if let Some(value) = value.strip_prefix('/') {
                    Button::Div(value.parse().expect("invalid value"))
                } else {
                    Button::Append(value.parse().expect("invalid value"))
                }
            }
        }
    }
}
