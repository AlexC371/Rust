use rusqlite::{Connection, Result, params};
struct Ping {
    name: String,
}
struct Count {
    name: String,
}
struct Times {
    name: String,
    nr: u32,
}
struct Bk {
    conn: Connection,
}
trait Comenzi {
    fn get_name(&self) -> String;
    fn exec(&mut self, args: &[String]);
}
impl Comenzi for Ping {
    fn get_name(&self) -> String {
        self.name.clone()
    }
    fn exec(&mut self, _args: &[String]) {
        println!("pong");
    }
}
impl Comenzi for Count {
    fn get_name(&self) -> String {
        self.name.clone()
    }
    fn exec(&mut self, args: &[String]) {
        println!("nr argumente:{}", args.len());
    }
}
impl Comenzi for Times {
    fn get_name(&self) -> String {
        self.name.clone()
    }
    fn exec(&mut self, _args: &[String]) {
        self.nr += 1;
        println!("{}", self.nr);
    }
}
impl Bk {
    fn new() -> Result<Bk> {
        let conn = Connection::open("bookmarks.db")?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS bookmarks (
                name TEXT NOT NULL,
                url TEXT NOT NULL
            )",
            (),
        )?;

        Ok(Bk { conn })
    }

    fn add(&self, name: &str, url: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO bookmarks (name, url) VALUES (?1, ?2)",
            params![name, url],
        )?;

        println!("Bookmark adaugat!");
        Ok(())
    }

    fn search(&self, name: &str) -> Result<()> {
        let pattern = format!("%{}%", name);

        let mut stmt = self
            .conn
            .prepare("SELECT name, url FROM bookmarks WHERE name LIKE ?1")?;

        let bookmarks = stmt.query_map(params![pattern], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;

        for bookmark in bookmarks {
            match bookmark {
                Ok((name, url)) => {
                    println!("Name: {}, URL: {}", name, url);
                }
                Err(e) => println!("Eroare la citirea bookmark-ului: {}", e),
            }
        }

        Ok(())
    }
}

impl Comenzi for Bk {
    fn get_name(&self) -> String {
        String::from("bk")
    }

    fn exec(&mut self, args: &[String]) {
        if args.is_empty() {
            println!("Utilizare: bk add/search");
            return;
        }

        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    println!("Utilizare: bk add <name> <url>");
                    return;
                }

                match self.add(&args[1], &args[2]) {
                    Ok(()) => {}
                    Err(e) => println!("Eroare: {}", e),
                }
            }

            "search" => {
                if args.len() < 2 {
                    println!("Utilizare: bk search <name>");
                    return;
                }

                match self.search(&args[1]) {
                    Ok(()) => {}
                    Err(e) => println!("Eroare: {}", e),
                }
            }

            _ => {
                println!("Comanda bk necunoscuta!");
            }
        }
    }
}

struct Terminal {
    commands: Vec<Box<dyn Comenzi>>,
}
impl Terminal {
    fn new() -> Terminal {
        Terminal {
            commands: Vec::new(),
        }
    }
    fn register(&mut self, comm: Box<dyn Comenzi>) {
        self.commands.push(comm);
    }
    fn run(&mut self, filename: &str) -> Result<(), std::io::Error> {
        let content = std::fs::read_to_string(filename)?;

        for line in content.lines() {
            let mut parts = line.split_whitespace();

            if let Some(command_name) = parts.next() {
                let args: Vec<String> = parts.map(String::from).collect();

                if command_name == "stop" {
                    break;
                }
                let mut ok = false;
                for h in &mut self.commands {
                    if h.get_name() == command_name.to_ascii_lowercase() {
                        h.exec(&args);
                        ok = true;
                        break;
                    } else if command_name.len() == h.get_name().len() {
                        let mut not_matching = 0;
                        let x: Vec<char> = h.get_name().chars().collect();
                        let y: Vec<char> = command_name.chars().collect();
                        let mut i = 0;
                        while i < y.len() - 1 {
                            if x[i] == y[i + 1] && x[i + 1] == y[i] {
                                i += 2;
                                not_matching += 1;
                                ok = true;
                            } else if x[i] == y[i] && x[i + 1] == y[i + 1] {
                                i += 2;
                            } else {
                                i += 1;
                            }
                        }
                        if not_matching == 1 {
                            ok = true;
                            println!("Sugestie : {}", h.get_name());
                        }
                    }
                }
                if !ok {
                    println!("Eroare, comanda {} nu exista", command_name);
                }
            }
        }

        Ok(())
    }
}
fn main() {
    let mut terminal = Terminal::new();

    terminal.register(Box::new(Ping {
        name: String::from("ping"),
    }));

    terminal.register(Box::new(Count {
        name: String::from("count"),
    }));

    terminal.register(Box::new(Times {
        name: String::from("times"),
        nr: 0,
    }));
    match Bk::new() {
    Ok(bk) => terminal.register(Box::new(bk)),
    Err(e) => {
        println!("Nu s-a putut deschide baza de date: {}", e);
        return;
    }
}
    match terminal.run("src/commands.txt") {
        Ok(()) => println!("Executie terminata!"),
        Err(e) => println!("Eroare: {}", e),
    }
}
