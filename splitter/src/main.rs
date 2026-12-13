use std::env;
use std::fs;
use std::path::Path;
#[derive(PartialEq, Debug)]
enum Comm {
    Split { file: String, size: u64 },
    Unsplit { file: String },
}
fn size_to_number(t: &str) -> Result<u64, Box<dyn std::error::Error>> {
    let s = t.to_lowercase();
    let (name, tip) = if let Some(h) = s.strip_suffix("k") {
        (h, 1024)
    } 
    else if let Some(h) = s.strip_suffix("kb") {
        (h, 1024)
    }
    else if let Some(h) = s.strip_suffix("m") {
        (h, 1024 * 1024)
    }
    else if let Some(h) = s.strip_suffix("mb") {
        (h, 1024 * 1024)
    } 
    else if let Some(h) = s.strip_suffix("g") {
        (h, 1024 * 1024 * 1024)
    }
    else if let Some(h) = s.strip_suffix("gb") {
        (h, 1024 * 1024 * 1024)
    } else if let Some(h) = s.strip_suffix("b") {
        (h, 1)
    } else {
        (s.as_str(),  1)
    };
    let nr = name.parse::<u64>()?;
    Ok(nr * tip)
}
fn split(file: &str, x: u64) -> Result<(), Box<dyn std::error::Error>>
{
    if x == 0 
    {
        return Err("Eroare: care este marimea fisierului?".into());
    }
    let date = fs::read(file)?;
    let mut nr = 1;
    let step = x as usize;
    let mut start = 0;
    while start < date.len()
    {
       let mut sfarsit = start + step;
       if sfarsit > date.len()
       {
        sfarsit = date.len();
       }
       let b = &date[start..sfarsit];
       let nume = format!("{}.part{:04}.split", file, nr);
       fs::write(nume, b)?;
       nr += 1;
       start = sfarsit;
    }  
    Ok(())
}
fn unsplit (file: &str) -> Result<(), Box<dyn std::error::Error>>
{
    let mut v = Vec::new();
    let mut nr = 1;
    loop
    {
        let name = format!("{}.part{:04}.split",file,nr);
        if !Path::new(&name).exists()
        {
            break;
        }
        let b = fs::read(&name)?;
        v.extend_from_slice(&b);
        nr += 1;
    }
    fs::write(file, &v)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c: Vec<String> = env::args().collect();
    let v: Vec<&str> = c.iter().map(|c| c.as_str()).collect();
    let comanda = match v.as_slice() {
        [_, "split", n, "-s", m] => Comm::Split {
            file: n.to_string(),
            size: size_to_number(m)?,
        },
        [_, "unsplit", n] => Comm::Unsplit {
            file: n.to_string(),
        },
        _ => return Err("Eroare".into()),
    };
    match comanda {
        Comm::Split { file, size } => split(&file, size)?,
        Comm::Unsplit { file } => unsplit(&file)?,
    }
    Ok(())
}
