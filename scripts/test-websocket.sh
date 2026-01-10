#!/bin/bash
echo "Testing WebSocket connection..."
echo "Connecting to ws://localhost:8080/ws"
echo "Press Ctrl+C to exit"
websocat ws://localhost:8080/ws || echo "Install websocat: brew install websocat"
