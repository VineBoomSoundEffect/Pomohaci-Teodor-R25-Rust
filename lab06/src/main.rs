use std::{io, fs};
use rusqlite;

struct Bookmark {
    name: String,
    url:  String,
}

trait Command {
    fn get_name(&self);
    // Metodele exec() sunt mai simple in commit-ul precedent, cand
    // nu am rezolvat inca P2
    fn exec(&self, state: &mut TerminalState) -> Result<(), rusqlite::Error>;
}

struct PingCommand {
}
impl Command for PingCommand {
    fn get_name(&self) {
        println!("ping");
    }
    fn exec(&self, state: &mut TerminalState) -> Result<(), rusqlite::Error> {
        println!("pong");
        Ok(())
    }
}

struct CountCommand {
    nargs: usize,
}
impl Command for CountCommand {
    fn get_name(&self) {
        println!("count");
    }
    fn exec(&self, state: &mut TerminalState) -> Result<(), rusqlite::Error> {
        println!("nargs: {}", self.nargs);
        Ok(())
    }
}

struct TimesCommand {
}
impl Command for TimesCommand {
    fn get_name(&self) {
        println!("times");
    }
    fn exec(&self, state: &mut TerminalState) -> Result<(), rusqlite::Error> {
        state.times += 1;
        println!("times_count now: {}", state.times);
        Ok(())
    }
}

enum BkSubcommand { ADD, SEARCH }
struct BkCommand {
    subcommand: BkSubcommand,
    name: String,
    url:  String,
}

impl Command for BkCommand {
    fn get_name(&self) {
        println!("bk");
    }
    fn exec(&self, state: &mut TerminalState) -> Result<(), rusqlite::Error> {
        match self.subcommand {
            BkSubcommand::ADD => {
                state.conn.execute("insert into bookmarks (name, url) values (?1, ?2);", (self.name.clone(), self.url.clone()))?;
                Ok(())
                }
            BkSubcommand::SEARCH => {
                let mut stmt = state.conn.prepare("select * from bookmarks")?;
                let iter = stmt.query_map([], |row| {
                    Ok(Bookmark{
                        name: row.get("name")?,
                        url:  row.get("url")?,
                    })
                })?;
                for i in iter {
                    let i = i?;
                    if i.name.contains(self.name.clone().as_str()) {
                        println!("name: {}; url: {}", i.name, i.url);
                    }
                }
                println!();
                Ok(())
            }
        }
    }
}

struct TerminalState {
    times: usize,
    conn: rusqlite::Connection,
}
struct Terminal {
    commands: Vec<Box<dyn Command>>,
    // metoda exec() din Command trebuie sa modifice starea din terminal.
    // As fi putut lasa doar times, iar exec sa aiba signatura (&self, usize),
    // dar am lasat asa pentru generalitate. In plus, putem extinde terminalul
    // din P1 pentru a putea rezolva P2!
    state: TerminalState,
}

impl Terminal {
    fn new() -> Result<Terminal, rusqlite::Error> {
        fs::write("persons.db", "");
        let conn = rusqlite::Connection::open("persons.db")?;
        let create = r"
            create table if not exists bookmarks (
                name text    not null,
                url  text    not null
            );
        ";
        conn.execute(create, ())?;
        Ok(Terminal{
            commands: Vec::<Box<dyn Command>>::new(),
            state: TerminalState{
                times: 0,
                conn: conn,
            }
        })
    }
    fn register(&mut self, command: Box<dyn Command>) {
        self.commands.push(command);
    }
    fn run(&mut self) {
        for command in &mut self.commands {
            command.exec(&mut self.state);
        }
    }
}

fn get_words_from_line(line: String) -> Vec<String> {
    let mut words = Vec::<String>::new();
    for word in line.split(" ") {
        if !word.is_empty() {
            words.push(word.to_string());
        }
    }
    words
}

fn read_commands_from_file(terminal: &mut Terminal, file: String) -> Result<(), rusqlite::Error>{
    let contents = fs::read_to_string(file);
    match contents {
        Ok(contents) => {
            for line in contents.lines() {
                let words = get_words_from_line(line.to_string());
                if words.len() != 0 {
                    match words[0].as_str() {
                        "ping" => {
                            terminal.register(Box::new(PingCommand {}));
                        }
                        "count" => {
                            terminal.register(Box::new(CountCommand {nargs: words.len()-1}));
                        }
                        "times" => {
                            terminal.register(Box::new(TimesCommand {}));
                        }
                        "bk" => {
                            terminal.register(
                                match words[1].as_str() {
                                    "add" => {
                                        Box::new(BkCommand{
                                            subcommand: BkSubcommand::ADD,
                                            name: words[2].clone(),
                                            url:  words[3].clone(),
                                        })
                                    }
                                    "search" => {
                                        Box::new(BkCommand{
                                            subcommand: BkSubcommand::SEARCH,
                                            name: words[2].clone(),
                                            url: String::new(),
                                        })
                                    }
                                    _ => {todo!()}
                            })
                        }
                        "stop" => {break;}
                        _ => {}
                    }
                }
            }
            Ok(())
        }
        Err(_) => { Ok(()) }
    }
}

fn main() {
    let Ok(mut terminal) = Terminal::new() else { todo!() };
    read_commands_from_file(&mut terminal, "input.txt".to_string());
    terminal.run();




}
