//! The server by itself, for development. Players don't run this: the loader's
//! dinput8.dll holds the same server and starts it inside the game.

fn main() -> std::io::Result<()> {
    fut13server::run()
}
