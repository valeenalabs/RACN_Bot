#!/usr/bin/env fish

# FMBY Bot Auto-Restart Script
# Keeps the bot running and restarts it if it crashes

echo "Starting FMBY Bot with auto-restart..."

while true
    echo "$(date): Starting bot..."
    
    # Run the bot and capture exit code
    cargo run --release
    set exit_code $status
    
    echo "$(date): Bot exited with code $exit_code"
    
    if test $exit_code -eq 0
        echo "Bot shut down cleanly, exiting restart loop"
        break
    else
        echo "Bot crashed, restarting in 5 seconds..."
        sleep 5
    end
end

echo "Bot restart script finished"