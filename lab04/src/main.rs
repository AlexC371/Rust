use std::{fs, io};
fn longest_line() -> Result<(), io::Error> {
    let s = fs::read_to_string("src/laborator4.txt")?;
    let mut maxbychar = 0;
    let mut nr = 0;
    let mut line = 0;
    let mut llb = 0;
    let mut llc = 0;
    let mut nr1 = 0;
    let mut maxbyline = 0;
    for lines in s.lines() {
        line += 1;
        for _i in lines.chars() {
            nr += 1;
        }
        for _j in lines.bytes() {
            nr1 += 1;
        }
        if nr > maxbychar {
            maxbychar = nr;
            llc = line;
        }
        if maxbyline < nr1 {
            maxbyline = nr1;
            llb = line;
        }
        nr1 = 0;
        nr = 0;
    }
    println!("{}", llb);
    println!("{}", llc);
    Ok(())
}
fn rot13() -> Result<(), io::Error> {
    let s = fs::read_to_string("src/ex2")?;
    let mut c: u8;
    let mut t: String = String::from("");
    let mut j: char;
    for i in s.chars() {
        if i.is_ascii_uppercase() {
            let mut nr: u8 = 0;
            if (i as u8) + 13 > b'Z' {
                c = i as u8;
                while c != b'Z' {
                    c += 1;
                    nr += 1;
                }
                let dif = 13 - nr - 1;
                c = b'A';
                c += dif;
                j = c as char;
                t.push(j);
            } else {
                c = i as u8;
                c += 13;
                j = c as char;
                t.push(j);
            }
        }
    }
    println!("{}", t);
    Ok(())
}
fn abreviere() -> Result<String, io::Error> {
    let s = fs::read_to_string("src/abreviere.txt")?;
    let mut t: String = String::new();
    let mut f: String = String::new();
    for i in s.chars() {
        if i == ' ' || i == '\n' || i == '\r' {
            if t == "pt" || t == "ptr" {
                f.push_str("pentru");
                f.push(' ');
            } else if t == "dl" {
                f.push_str("domnul");
                f.push(' ');
            } else if t == "dna" {
                f.push_str("doamna");
                f.push(' ');
            } else {
                f.push_str(&t);
                f.push(' ');
            }
            t = String::new();
        } else {
            t.push(i);
        }
    }
    if t == "pt" || t == "ptr" {
        f.push_str("pentru");
    } else if t == "dl" {
        f.push_str("domnul");
    } else if t == "dna" {
        f.push_str("doamna");
    } else {
        f.push_str(&t);
    }
    println!("{}", f);
    Ok(f)
}
fn read() -> Result<(), io::Error> {
    let s = fs::read_to_string("C:/Windows/System32/drivers/etc/hosts")?;

    let mut ip = String::new();
    let mut host = String::new();

    let mut is_comment = false;
    let mut word_count = 0;

    for i in s.chars() {
        if i == '\n' {
            if is_comment == false && !ip.is_empty() && !host.is_empty() {
                println!("{} => {}", host, ip);
            }

            ip = String::new();
            host = String::new();
            is_comment = false;
            word_count = 0;
        } else if is_comment == true {
            continue;
        } else if i == '#' && ip.is_empty() {
            is_comment = true;
        } else if i == ' ' || i == '\t' || i == '\r' {
            if word_count == 0 && !ip.is_empty() {
                word_count = 1;
            } else if word_count == 1 && !host.is_empty() {
                word_count = 2;
            }
        } else {
            if word_count == 0 {
                ip.push(i);
            } else if word_count == 1 {
                host.push(i);
            }
        }
    }
    if is_comment == false && !ip.is_empty() && !host.is_empty() {
        println!("{} => {}", host, ip);
    }

    Ok(())
}
fn main() {
    match longest_line() {
        Ok(()) => println!("ok"),
        Err(e) => println!("Eroare {}", e),
    }
    match rot13() {
        Ok(()) => println!("ok"),
        Err(e) => println!("Eroare {}", e),
    }
    match abreviere() {
        Ok(_c) => println!("ok"),
        Err(e) => println!("Eroare: {}", e),
    }
    match read() {
        Ok(_c) => println!("ok"),
        Err(e) => println!("Eroare: {}", e),
    }
}
