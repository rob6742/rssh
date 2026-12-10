# rssh
a minimalist shell program made in rust
## this code is licensed over the GPLv2 license please see "LICENSE" for more details
### rssh(short for "Rust Simple Shell") is a experimental minimal blazing-fast shell program made in rust
#### quick comparison with bash(Bourne Again SHell):
##### lines of source code:
###### bash: 50000-100000+ lines.
###### rssh: 39 lines.
##### main lang:
####### bash: C and bash scripting.
####### rssh: Rust.
##### stage:
####### bash: stable.
####### rssh: experimental.
##### customization:
####### bash: large.
####### rssh: none/small.
##### auto completion(with tab)
####### bash: yes.
####### rssh: no.
#### clone
```
git clone https://github.com/rob6742/rssh.git && cd rssh/
```
#### check
```
cargo fmt && cargo check && cargo test && cargo clippy
```
##### if you get any error or warning please make a issue with the error or warning message
#### build and run
```
cargo build --release && cargo run --release
```
### Contributing
#### if you have any suggestion fix issue etc please make a issue or a pull request
