# Audio assets

Put WAV source audio in this directory. WAV is the deterministic input format for the current native FFT analyzer. Generated audio files are ignored by Git.

Convert MP3 or other formats with FFmpeg before analysis:
ffmpeg -i input.mp3 -ar 48000 -ac 2 assets/audio/input.wav

ElevenLabs generation and Whisper transcription are intentionally optional and are not yet wired into the CLI.
