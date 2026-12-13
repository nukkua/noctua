#[derive(Debug)]
struct Track {
    path: String,
    title: String,
    artist: String,
    album: String,
    duration_ms: u128,

}

#[derive(Debug)]
enum Mode {
    Normal,
    Search,
    Command
}

fn get_mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Normal => "NORMAL",
        Mode::Search => "SEARCH",
        Mode::Command => "COMMAND",
    }
}

impl Track {
    fn display_duration(&self) -> String {
        let m = self.duration_ms / 60_000;
        let ss = (self.duration_ms % 60_000) / 1_000;

        format!("{}:{:02}", m, ss)
    }
}

fn print_track(track: &Track) {
    println!("{:?}", track);
}

fn main() {
    let track = Track {
        path: "Frank Sinatra/Nothing But The Best/NA - My Way (2008 Remastered).m4a".to_string(),
        title: "My Way (2008 Remastered)".to_string(),
        artist: "Frank Sinatra".to_string(),
        album: "Nothing But The Best".to_string(),
        duration_ms: 187000,
    };
    print_track(&track);
    print_track(&track);
    println!("{}", track.display_duration());
    println!("{}", get_mode(Mode::Normal));
    println!("{}", get_mode(Mode::Search));
    println!("{}", get_mode(Mode::Command));


}
