# Automative Stocking 

This application was designed for the automative components stocking purposes. It was written in
Rust binding of GTK4 framework purely and used SQLite database integration for component recording.

There are two dependencies that you have to add your development environment:

```shell
$ cargo add gtk4
$ cargo add rusqlite
```

Of course, these libraries were written originally in C so that make sure you have the appropriate
libraries. For Ubuntu, you can get these with below command:

```shell
$ sudo apt update
$ sudo apt install libgtk-4-dev sqlite3 libsqlite3-dev
```

The application, in simply, is a user-interface which interact with the database connection to
make its operations. After you get the all dependencies correctly, you can run this application
with:

```shell
$ cargo run --release
```

Important point in here is the database connection path. I encoded it as `DB_PATH` in the 
`src/config.rs` file. You should change it according to your situation. Given ablosute database
path is the good way to run the application from elsewhere in the host environment.

Above command is gonna run the application from the project path. But if you want to use the
program, you need to "distribute" it. It is highly dependent to the host's environment. As an
example, I will show that how this is done on Ubuntu (or any Debian distribution). You probably
know that the applications are distributed over Debian packages called `.deb`. So the first
step should be creating an appropriate package. If this application would be based on C/C++, the
creating `.deb` package would need the tramedious work. But thanks to Rust ecesystem, we have
the another good option called `cargo-deb`:

```shell
$ sudo apt update
$ sudo apt install cargo-deb
```

Above command install the `deb` command to the Cargo so that it will handle the all details about
creating Debian packages!

```shell
$ cargo deb
```

Above command will generate the `target/debian/stocking_*.deb` package directly according to the
`[package.metadata.deb]` section in `Cargo.toml`. Also under the `data/` directory, there are the
icon and settings of the menu application.

After that, this package can be installed as being other packages:

```shell
$ sudo apt install target/debian/stocking_*.deb
```

That's it! For now, the application can be run as standalone from the GNOME/KDE menu!
