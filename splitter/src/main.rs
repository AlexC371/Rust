use std::env;
#[derive(PartialEq)]
#[derive(Debug)]
enum Comm 
{
    Split {file: String, size: String},
    Unsplit {file: String},
}
fn main() -> Result<(), Box<dyn std::error::Error>>{
    let c : Vec<String> = env::args().collect();
    let v : Vec<&str> = c.iter().map(|c| c.as_str()).collect();
    let comanda = match v.as_slice() {
       [_ , "split", n , "-s" , m] => Comm::Split{file: n.to_string(), size: m.to_string()},    
       [_, "unsplit",  n] => Comm::Unsplit{file: n.to_string()},
       _ => return Err("Eroare".into()),
    };
     println!("{:?}", comanda);
    Ok(())
}
