# Draft Claw - Eternal Card Game Companion

An intelligent companion application for the Eternal Card Game that enhances the drafting experience through automated card recognition and collaborative drafting via Discord.

## Features

### Discord Bot Mode (Primary)
- **Collaborative Drafting**: Draft together with friends in real-time via Discord
- **Vote System**: Multiple users can vote on card picks
- **Draft Tracking**: Automatic tracking of picks and deck composition
- **Card Lookup**: Quick card information lookup with fuzzy matching
- **Real-time Updates**: Automatic notifications when new picks are available

### Screen Capture Mode
- **OCR-Based Recognition**: Automatically reads cards from Android emulator using Tesseract
- **Fuzzy Matching**: Handles typos and OCR errors with edit distance algorithms
- **Rating Overlay**: Shows card ratings during drafts
- **Auto-Selection**: Can automatically pick cards based on ratings
- **Image Upload**: Uploads draft screenshots to Imgur for sharing

## Architecture

```
┌─────────────┐         ┌──────────────┐
│   Discord   │◄───────►│   Bot        │
│   Users     │         │  (Serenity)  │
└─────────────┘         └──────┬───────┘
                               │
                               ▼
                        ┌──────────────┐
                        │  SurrealDB   │
                        │  - Records   │
                        │  - Votes     │
                        │  - Games     │
                        └──────▲───────┘
                               │
                               │
┌─────────────┐         ┌──────┴───────┐
│  Android    │◄───────►│  Capture     │
│  Emulator   │  ADB    │  (OCR/CV)    │
└─────────────┘         └──────────────┘
```

## Installation

### Prerequisites

- Rust 1.70 or later
- Docker (for deployment)
- SurrealDB instance
- Discord Bot Token (for bot mode)
- Android emulator with ADB (for capture mode)

### Environment Variables

Create a `.env` file or set the following environment variables:

#### Required for Bot Mode
```bash
DISCORD_TOKEN=your_discord_bot_token_here
SURREAL_DB_HOST=https://your-surreal-db-host
SURREAL_DB_USER=your_db_username
SURREAL_DB_PASS=your_db_password
```

#### Required for Capture Mode
```bash
ANDROID_HOST=127.0.0.1:5555  # Your Android emulator address
IMGUR_CLIENT_ID=your_imgur_client_id
GAME_ID=your_game_id  # For non-interactive mode
```

### Building

#### Bot Mode (Default)
```bash
cargo build --release
```

#### Capture Mode
```bash
cargo build --release --features capture
```

#### Capture Mode with Interactive UI
```bash
cargo build --release --features capture-interactive
```

### Running

#### Bot Mode
```bash
# Ensure all environment variables are set
export DISCORD_TOKEN=...
export SURREAL_DB_HOST=...
export SURREAL_DB_USER=...
export SURREAL_DB_PASS=...

cargo run --release
```

#### Capture Mode
```bash
# Ensure capture-specific variables are set
export ANDROID_HOST=127.0.0.1:5555
export IMGUR_CLIENT_ID=...

cargo run --release --features capture
```

## Discord Bot Usage

### Commands

All bot commands start with `!draft`:

#### Register a Game
```
!draft reg <game_id>
```
Registers a draft game to the current channel. Game ID must be 8 alphanumeric characters.

**Example:** `!draft reg AbCd1234`

#### Own a Game
```
!draft own <game_id>
```
Takes ownership of a draft game and registers it to your channel.

**Example:** `!draft own AbCd1234`

#### Vote for a Card
```
!draft vote <card_index>
```
Vote for a card in the current pick. Card index must be 0-11.

**Example:** `!draft vote 5`

#### Commit a Pick
```
!draft commit
```
Commits the most voted card for the current pick.

#### View Deck
```
!draft deck
```
Shows the current deck list for the active game.

#### Get Help
```
!draft help
```
Shows available commands.

### Card Lookup

```
!card <card_name>
```

Looks up card information. Supports fuzzy matching and handles typos.

**Examples:**
- `!card stoneshaker`
- `!card torch` (finds "Torch")
- `!card granite waystone`

## Development

### Project Structure

```
draft-claw/
├── src/
│   ├── main.rs              # Entry point
│   ├── bot.rs               # Discord bot implementation
│   ├── capture.rs           # Screen capture orchestration
│   ├── db_access.rs         # Database operations
│   ├── card_loader.rs       # Card data loading
│   ├── models/              # Data models
│   ├── bot/                 # Bot-specific modules
│   └── capture/             # Capture-specific modules
├── resource/
│   ├── eternal-cards.json   # Card database
│   ├── card_rating.txt      # Card ratings
│   └── discord_channels.txt # Whitelisted channels
└── Dockerfile.bot           # Bot deployment container
```

### Running Tests

```bash
cargo test
```

### Code Quality

```bash
# Check for compilation errors
cargo check

# Run clippy for linting
cargo clippy

# Format code
cargo fmt
```

## Deployment

### Docker (Bot Mode)

```bash
# Build the Docker image
docker build -f Dockerfile.bot -t draft-claw-bot .

# Run with environment variables
docker run -e DISCORD_TOKEN=... -e SURREAL_DB_HOST=... \
  -e SURREAL_DB_USER=... -e SURREAL_DB_PASS=... \
  draft-claw-bot
```

### fly.io

```bash
# Install flyctl
curl -L https://fly.io/install.sh | sh

# Deploy
flyctl deploy
```

## Data Sources

- **Tesseract OCR Data**: [tesseract-ocr/tessdata_best](https://github.com/tesseract-ocr/tessdata_best)
- **Eternal Card Data**: [EternalWarcry](https://eternalwarcry.com)
- **Set 14 Ratings**: Provided by Isomorphic

## Technologies

- **Language**: Rust 🦀
- **Discord**: [Serenity](https://crates.io/crates/serenity)
- **Database**: [SurrealDB](https://surrealdb.com)
- **Hosting**: [fly.io](https://fly.io)
- **OCR**: [Tesseract](https://github.com/tesseract-ocr/tesseract)
- **Computer Vision**: [OpenCV](https://opencv.org/)
- **Image Upload**: [Imgur API](https://api.imgur.com/)

## Contributing

Contributions are welcome! Please ensure:

1. Code compiles without warnings
2. Tests pass (`cargo test`)
3. Code is formatted (`cargo fmt`)
4. Clippy checks pass (`cargo clippy`)

## Recent Improvements

- ✅ Fuzzy card matching with edit distance
- ✅ Discord message splitting (2000 char limit)
- ✅ Proper error handling (no more panics)
- ✅ Input validation for game IDs and card indices
- ✅ Comprehensive error messages

## License

[Add your license here]

## Support

For bugs and feature requests, please open an issue on GitHub.
