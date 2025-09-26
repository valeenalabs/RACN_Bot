#!/usr/bin/env fish

while true
    echo "Starting Raccoonbot..."
    cargo build
    cargo run --bin raccoonbot

    set exit_code $status
    if test $exit_code -eq 0
        echo "Application exited normally"
    else
        echo "Application crashed with exit code: $exit_code"
    end

    echo "Restarting in 2 seconds..."
    sleep 2
end
