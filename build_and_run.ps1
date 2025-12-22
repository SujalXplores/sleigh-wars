# Build and Run Sleigh Wars
Write-Host "Building WASM..." -ForegroundColor Green
cargo build --release --target wasm32-unknown-unknown

Write-Host "Exporting to web..." -ForegroundColor Green
# Use turbo from PATH, or specify local path if needed
# turbo export . -o www
 .\turbo-cli\turbo-0.9.0-x86_64-pc-windows-gnu\turbo.exe export . -o www

Write-Host "Starting server..." -ForegroundColor Green
cd www
node server.js