# Reminder

Simple Rust program that shows desktop notifications every X minutes.

Created because constant reminders help fight procrastination and make me (and hopefully you) actually do something useful instead of wasting life.

## Features
- Interval in minutes via `--time`
- Optional age for "years left" message
- Uses notify-rust for native notifications

## Installation
### Option 1: from source
```bash
  git clone https://github.com/endingofourlife/adhd-reminder.git
  cd reminder
  cargo install --path .
```

### Option 2: direct install from git (after you push)
```bash
  cargo install --git https://github.com/endingofourlife/adhd-reminder.git
```

## Usage
```bash
  reminder --time 30 --age 27
  reminder # defaults: 30 min, no age
```
