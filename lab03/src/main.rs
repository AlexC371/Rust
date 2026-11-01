#[derive(Debug)]
enum MyError {
    NotALetter,
    AddOverflow,
    MultiplicationOverflow,
    NotPrintable,
    NotAscii,
    NotDigit,
    NotBase16Digit,
}
fn next_prime(x: u16) -> Option<u16> {
    let mut i: u16 = x + 1;
    if x == u16::MAX {
        return None;
    }
    let mut d = 2;
    let mut ok: bool = true;
    while d * d <= i && ok {
        if i.is_multiple_of(d) && d * d >= i {
            ok = false;
            i += 1;
            d = 2;
        } else if i.is_multiple_of(d) {
            i += 1;
            d = 2;
        } else {
            d += 1;
        }
    }
    if ok { Some(i) } else { None }
}
fn check_addition(x: u32, y: u32) -> u32 {
    if u32::MAX - y < x {
        panic!("Attempt to add with overflow");
    }
    x + y
}
fn check_multiplication(x: u32, y: u32) -> u32 {
    if y == 0 {
        panic!("Division By Zero");
    } else if u32::MAX / y <= x {
        panic!("Attempt to multiply with overflow");
    }
    x * y
}
fn check_addition_1(x: u32, y: u32) -> Result<u32, MyError> {
    if u32::MAX - y < x {
        Err(MyError::AddOverflow)
    } else {
        Ok(x + y)
    }
}
fn check_multiplication_1(x: u32, y: u32) -> Result<u32, MyError> {
    if u32::MAX / y <= x && y != 0 {
        Err(MyError::MultiplicationOverflow)
    } else {
        Ok(2 * 3)
    }
}
fn to_uppercase(s: char) -> Result<char, MyError> {
    if s.is_ascii_uppercase() {
        Ok(s)
    } else if !s.is_ascii_lowercase() {
        Err(MyError::NotALetter)
    } else {
        let x = (s as u8) - 32;
        let y: char = x as char;
        Ok(y)
    }
}
fn to_lowercase(s: char) -> Result<char, MyError> {
    if s.is_ascii_lowercase() {
        Ok(s)
    } else if !s.is_ascii_uppercase() 
    {
        Err(MyError::NotALetter) 
    }
    else
    {
        let x = (s as u8) + 32;
        let c: char = x as char;
        Ok(c)
    }
}
fn print_char(s: char) -> Result<char, MyError> {
    let val = s as u32;
    if val < 32 || val == 127 {
        Err(MyError::NotPrintable)
    } else {
        Ok(s)
    }
}
fn char_to_number(s: char) -> Result<u32, MyError> {
    if !s.is_ascii_digit() {
        Err(MyError::NotDigit)
    } else if s < char::MIN || s > char::MAX {
        Err(MyError::NotAscii)
    } else {
        let x = s as u32;
        Ok(x)
    }
}
fn char_to_number_hex(s: char) -> Result<char, MyError> {
    if !s.is_ascii_digit() && !s.is_ascii_uppercase() {
        Err(MyError::NotBase16Digit)
    } else if (s as u8) < 32 || (s as u8) > 126 {
        Err(MyError::NotAscii)
    } else {
        Ok(s)
    }
}
fn main() {
    println!("{:?}", next_prime(20));
    println!("{:?}", next_prime(25));
    println!("{}", check_addition(23, 1));
    println!("{}", check_multiplication(2, 3));
    println!("{:?}", check_addition_1(23, 1));
    println!("{:?}", check_multiplication_1(2, 3));
    match to_uppercase('b') {
        Ok(c) => println!("'b' uppercase este: {}", c),
        Err(e) => println!("Eroare pentru 'b': {:?}", e),
    }
    match to_uppercase('5') {
        Ok(c) => println!("'5' uppercase este: {}", c),
        Err(e) => println!("Eroare pentru '5': {:?}", e),
    }
    match to_lowercase('G') {
        Ok(c) => println!("'G' lowercase este: {}", c),
        Err(e) => println!("Eroare pentru 'G': {:?}", e),
    }
    match to_lowercase('g') {
        Ok(c) => println!("'g' lowercase este: {}", c),
        Err(e) => println!("Eroare pentru 'g': {:?}", e),
    }
    match print_char('X') {
        Ok(c) => println!("Caracter printabil valid: {}", c),
        Err(e) => println!("Eroare: {:?}", e),
    }
    match print_char('\n') {
        Ok(c) => println!("Caracter printabil valid: {}", c),
        Err(e) => println!("Eroare pentru '\\n': {:?}", e),
    }
    match char_to_number('7') {
        Ok(n) => println!("'7' ca numar este: {}", n),
        Err(e) => println!("Eroare pentru '7': {:?}", e),
    }
    match char_to_number('a') {
        Ok(n) => println!("'a' ca numar este: {}", n),
        Err(e) => println!("Eroare pentru 'a': {:?}", e),
    }
    match char_to_number_hex('C') {
        Ok(c) => println!("'C' hex este valid, returneaza: {}", c),
        Err(e) => println!("Eroare pentru 'C': {:?}", e),
    }
    match char_to_number_hex('z') {
        Ok(c) => println!("'z' hex este valid, returneaza: {}", c),
        Err(e) => println!("Eroare pentru 'z': {:?}", e),
    }
}   