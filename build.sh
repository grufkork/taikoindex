cd ./client/
bun run build
cd ../server/
cargo b --release
cp ./target/release/taikoindex .
