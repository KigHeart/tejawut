#!/bin/bash

# Tejawut - AI-Powered Penetration Testing Platform
# Project Structure Setup

echo "🔥 Setting up Tejawut project structure..."

# Create main directories
mkdir -p {backend,frontend,agents,docs,tests,tools,config}

# Backend structure (Rust)
cd backend
mkdir -p {src/{api,agents,core,models,utils},tests,benches}
cd ..

# Frontend structure
cd frontend
mkdir -p {src/{components,pages,services,utils,styles},public}
cd ..

# Agents directory
cd agents
mkdir -p {discovery,recon,attack,verification,reporting}
cd ..

# Tools directory
cd tools
mkdir -p {scanners,exploits,utilities}
cd ..

# Documentation
cd docs
touch {architecture.md,api.md,setup.md,agents.md}
cd ..

# Configuration
cd config
touch {agents.yaml,tools.yaml,database.yaml}
cd ..

echo "✅ Project structure created successfully!"
tree -L 2
