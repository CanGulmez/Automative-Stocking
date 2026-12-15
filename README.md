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
