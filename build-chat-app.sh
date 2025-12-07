#!/bin/bash

# Build script for CrimeAI Chat Application

echo "🚀 Building CrimeAI Chat Application..."
echo ""

# Clean previous build
echo "🧹 Cleaning previous build..."
cargo clean
echo ""

# Build release version
echo "🔨 Building release version..."
cargo build --release

if [ $? -eq 0 ]; then
    echo ""
    echo "✅ Build successful!"
    echo ""
    echo "📦 Binary location: ./target/release/adaptive-entity-engine"
    echo "📊 Binary size: $(du -h ./target/release/adaptive-entity-engine | cut -f1)"
    echo ""
    echo "🎯 To run the application:"
    echo "   ./target/release/adaptive-entity-engine"
    echo ""
    echo "📖 Documentation:"
    echo "   - Quick start: APP_README.md"
    echo "   - Full guide: USAGE_GUIDE.md"
    echo "   - Examples: example_data.txt, example_data.csv"
    echo ""
else
    echo ""
    echo "❌ Build failed!"
    exit 1
fi
