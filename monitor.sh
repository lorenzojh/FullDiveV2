#!/bin/bash

cd "$HOME/Documents/FullDiveV2"
mkdir -p logs
touch logs/fulldive.log

echo "FullDive Live Diagnostics"
echo "Press Control+C to exit."
echo ""

tail -n 40 -F logs/fulldive.log
