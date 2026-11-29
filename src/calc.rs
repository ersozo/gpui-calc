//! Calculator engine, independent of the UI so it can be unit-tested.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
            Op::Div => "÷",
        }
    }

    fn apply(self, a: f64, b: f64) -> Option<f64> {
        let r = match self {
            Op::Add => a + b,
            Op::Sub => a - b,
            Op::Mul => a * b,
            Op::Div if b == 0.0 => return None,
            Op::Div => a / b,
        };
        r.is_finite().then_some(r)
    }
}

const MAX_DIGITS: usize = 16;

#[derive(Debug)]
pub struct Calculator {
    /// Text currently shown in the main display.
    entry: String,
    /// Left-hand operand waiting for the pending operator.
    accumulator: Option<f64>,
    pending: Option<Op>,
    /// The next digit replaces `entry` instead of appending to it.
    overwrite: bool,
    /// Last operator + right operand, so repeated `=` repeats the operation.
    last: Option<(Op, f64)>,
    error: bool,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            entry: "0".into(),
            accumulator: None,
            pending: None,
            overwrite: true,
            last: None,
            error: false,
        }
    }
}

impl Calculator {
    pub fn display(&self) -> &str {
        if self.error { "Error" } else { &self.entry }
    }

    /// Small secondary line, e.g. "12 +".
    pub fn history(&self) -> String {
        match (self.accumulator, self.pending) {
            (Some(a), Some(op)) => format!("{} {}", format_number(a), op.symbol()),
            _ => String::new(),
        }
    }

    pub fn pending_op(&self) -> Option<Op> {
        if self.overwrite { self.pending } else { None }
    }

    /// True when "C" (clear entry) is more appropriate than "AC".
    pub fn has_entry(&self) -> bool {
        !self.overwrite && self.entry != "0"
    }

    fn value(&self) -> f64 {
        self.entry.parse().unwrap_or(0.0)
    }

    fn reset_if_error(&mut self) {
        if self.error {
            *self = Self::default();
        }
    }

    pub fn digit(&mut self, d: u8) {
        debug_assert!(d <= 9);
        self.reset_if_error();
        let c = (b'0' + d) as char;
        if self.overwrite {
            self.entry = c.to_string();
            self.overwrite = false;
        } else if self.entry == "0" {
            self.entry = c.to_string();
        } else if self.entry == "-0" {
            self.entry = format!("-{c}");
        } else if self.entry.chars().filter(char::is_ascii_digit).count() < MAX_DIGITS {
            self.entry.push(c);
        }
    }

    pub fn dot(&mut self) {
        self.reset_if_error();
        if self.overwrite {
            self.entry = "0.".into();
            self.overwrite = false;
        } else if !self.entry.contains('.') {
            self.entry.push('.');
        }
    }

    pub fn operator(&mut self, op: Op) {
        if self.error {
            return;
        }
        // Pressing operators back to back just swaps the pending one.
        if self.overwrite && self.pending.is_some() {
            self.pending = Some(op);
            return;
        }
        let rhs = self.value();
        let lhs = match (self.accumulator, self.pending) {
            (Some(a), Some(p)) => match p.apply(a, rhs) {
                Some(r) => r,
                None => return self.fail(),
            },
            _ => rhs,
        };
        self.accumulator = Some(lhs);
        self.entry = format_number(lhs);
        self.pending = Some(op);
        self.overwrite = true;
        self.last = None;
    }

    pub fn equals(&mut self) {
        if self.error {
            return;
        }
        let (lhs, op, rhs) = match (self.accumulator, self.pending) {
            (Some(a), Some(op)) => (a, op, self.value()),
            _ => match self.last {
                Some((op, rhs)) => (self.value(), op, rhs),
                None => return,
            },
        };
        match op.apply(lhs, rhs) {
            Some(r) => {
                self.entry = format_number(r);
                self.accumulator = None;
                self.pending = None;
                self.overwrite = true;
                self.last = Some((op, rhs));
            }
            None => self.fail(),
        }
    }

    pub fn negate(&mut self) {
        if self.error {
            return;
        }
        if self.overwrite && self.pending.is_some() {
            // Start a new negative entry for the right-hand operand.
            self.entry = "-0".into();
            self.overwrite = false;
        } else if let Some(rest) = self.entry.strip_prefix('-') {
            self.entry = rest.to_string();
        } else {
            self.entry.insert(0, '-');
        }
    }

    pub fn percent(&mut self) {
        if self.error {
            return;
        }
        let v = self.value();
        // "50 + 10 %" means 10% of 50, like most desk calculators.
        let r = match (self.accumulator, self.pending) {
            (Some(a), Some(Op::Add | Op::Sub)) => a * v / 100.0,
            _ => v / 100.0,
        };
        self.entry = format_number(r);
        self.overwrite = true;
    }

    pub fn backspace(&mut self) {
        if self.error {
            return *self = Self::default();
        }
        if self.overwrite {
            return;
        }
        self.entry.pop();
        if self.entry.is_empty() || self.entry == "-" {
            self.entry = "0".into();
        }
    }

    /// "C" when there is an entry, otherwise "AC".
    pub fn clear(&mut self) {
        if self.has_entry() && !self.error {
            self.entry = "0".into();
            self.overwrite = true;
        } else {
            *self = Self::default();
        }
    }

    fn fail(&mut self) {
        *self = Self::default();
        self.error = true;
    }
}

pub fn format_number(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let abs = v.abs();
    if !(1e-9..1e16).contains(&abs) {
        let s = format!("{v:.8e}");
        let (mantissa, exp) = s.split_once('e').unwrap();
        return format!("{}e{exp}", trim_zeros(mantissa));
    }
    // Keep ~15 significant digits to hide float noise (0.1 + 0.2).
    let int_digits = abs.log10().floor() as i32 + 1;
    let decimals = (15 - int_digits).clamp(0, 15) as usize;
    trim_zeros(&format!("{v:.decimals$}")).to_string()
}

fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(keys: &str) -> String {
        let mut c = Calculator::default();
        for k in keys.chars() {
            match k {
                '0'..='9' => c.digit(k as u8 - b'0'),
                '.' => c.dot(),
                '+' => c.operator(Op::Add),
                '-' => c.operator(Op::Sub),
                '*' => c.operator(Op::Mul),
                '/' => c.operator(Op::Div),
                '=' => c.equals(),
                '%' => c.percent(),
                'n' => c.negate(),
                'b' => c.backspace(),
                'c' => c.clear(),
                _ => panic!("bad key {k}"),
            }
        }
        c.display().to_string()
    }

    #[test]
    fn basics() {
        assert_eq!(run("12+7="), "19");
        assert_eq!(run("9-12="), "-3");
        assert_eq!(run("6*7="), "42");
        assert_eq!(run("1/4="), "0.25");
        assert_eq!(run("0.1+0.2="), "0.3");
    }

    #[test]
    fn chaining_and_repeat() {
        assert_eq!(run("2+3*4="), "20"); // left to right, like a desk calculator
        assert_eq!(run("2+3+"), "5");
        assert_eq!(run("2+*3="), "6");
        assert_eq!(run("2+3==="), "11");
    }

    #[test]
    fn errors_and_editing() {
        assert_eq!(run("5/0="), "Error");
        assert_eq!(run("5/0=7"), "7");
        assert_eq!(run("123b"), "12");
        assert_eq!(run("5n"), "-5");
        assert_eq!(run("5+n3="), "2");
        assert_eq!(run("50+10%="), "55");
        assert_eq!(run("12+3c4="), "16");
        assert_eq!(run("1..5*2="), "3");
    }

    #[test]
    fn formatting() {
        assert_eq!(format_number(1e20), "1e20");
        assert_eq!(format_number(-2.5), "-2.5");
        assert_eq!(format_number(1.0 / 3.0), "0.333333333333333");
    }
}
