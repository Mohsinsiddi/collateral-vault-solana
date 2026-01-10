#!/bin/bash
echo "Starting PostgreSQL..."
docker-compose up -d postgres
sleep 3
echo "PostgreSQL ready on localhost:5432"
