# mxl-gts-generator
Generates a [Greenwich Time Signal](https://en.wikipedia.org/wiki/Greenwich_Time_Signal) in float32 as an MXL audio flow.

## Features
- Zero latency by generating ahead of the current sample index
- Samples and chunks align exactly with the beginning of a second

## Configuration
Parameters can be changed through environment variables (easiest) or the command line.

Here are the defaults and their meanings:
```
# MXL domain path
DOMAIN_PATH=/dev/shm/mxl

# MXL flow ID
FLOW_ID=d9939faf-239a-438c-a18d-925fab608832

# Log level
RUST_LOG=info

# Audio channels
CHANNELS=2

# Audio sample rate
SAMPLE_RATE=48000

# Samples per written chunk (note: must fit evenly with period of sine at that sample rate)
CHUNK_SIZE=480

# Amplitude in dBFS
AMPLITUDE=-18

# Write the next chunk when MINIMUM_CHUNKS_AHEAD chunks are remaining (0.5 = when 50% of current chunk)
MINIMUM_CHUNKS_AHEAD=0.5

# Which minutes (multiples of) to emit the signal on (15 = every 15 minutes)
PIP_MINUTES=15
```

You should also configure the MXL domain in `compose.yaml`.

## Running
Run via `docker compose up -d`

## Demo
Run `listen_with_gst.sh` to listen to the signal. You will need the GStreamer MXL plugins for `mxlsrc`.

## Assumptions
- This currently assumes your kernel `tai_offset` is set correctly (to 37 seconds)
- The Dockerfile assumes by default that you're building and running this on the same host (recommended)
