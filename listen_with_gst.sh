#!/usr/bin/bash

gst-launch-1.0 -v \
  mxlsrc domain=/dev/shm/mxl audio-flow-id=d9939faf-239a-438c-a18d-925fab608832 ! \
  audioconvert ! "audio/x-raw,channels=2" ! \
  level message=true ! \
  volume volume=1 ! \
  audioresample ! autoaudiosink
