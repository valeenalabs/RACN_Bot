#!/usr/bin/env fish

while true
    echo "Starting Raccoonbot..."
    # cargo watch -w lib -x 'build -p raccoonbot' | rust-parallel cargo run
    #cargo watch -w lib -x 'build -p raccoonbot'
    cargo run

    set exit_code $status
    if test $exit_code -eq 0
        echo "Application exited normally"
    else
        echo "Application crashed with exit code: $exit_code"
    end

    echo "Restarting in 2 seconds..."
    sleep 2
end
