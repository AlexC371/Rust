use std::env;
use std::fs::{self, File};
use std::io::{Read, Write, BufReader, BufWriter};
use std::path::{Path, PathBuf};
#[derive(PartialEq)]
enum Comm 
{
    Split {file: String, size: String},
    Unsplit {file: String},
}
fn main() {
    
}
