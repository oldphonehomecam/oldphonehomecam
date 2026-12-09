# motionbox

A tiny container that reads recorded video from a fixed camera and keeps only what matters. It finds the **periods with movement** (people, animals, anything) and saves **one picture per period**, with boxes around what moved. Lights changing (lamps, sun, clouds, auto-exposure, night mode) do not count.

- Image: `scratch` plus two static binaries: a minimal ffmpeg (decoders only) and motionbox (Rust, no dependencies). 4.5 MB to pull, 16 MB on disk.
- Cost: one CPU thread at about 1% of one core per live camera (about 7 CPU-seconds per 10 minutes of 720p video) and under 40 MB of RAM.

## Run

```bash
docker build -t motionbox -f docker/motionbox.Dockerfile .   # from the repository root

# keep watching a folder of recordings (new files are picked up once untouched for 60 s)
docker run -d --name motionbox-kitchen --restart unless-stopped \
  --cpus 0.5 --memory 64m --user "$(id -u):$(id -g)" \
  -v ~/Videos/homecam/kitchen:/in:ro -v ~/Videos/homecam/kitchen-periods:/out \
  motionbox --watch --ignore .live. /in /out

# or one pass over a folder or a single file, then exit
docker run --rm --user "$(id -u):$(id -g)" -v /path/videos:/in:ro -v /path/out:/out motionbox /in /out
```

One container per camera. `docker run --rm motionbox --help` lists every option.

## Output

```
out/2026-12-06/13-19-45_to_13-20-00_16s.jpg   one picture per period: the moment with the most change, red boxes
out/2026-12-06/index.csv                      start,end,seconds,kind,peak_pct,moving_frames,image,source,offset_s
out/.motionbox-state                          last file done (watch mode resumes after it)
```

`kind` is one of:
- `motion`: something moved.
- `large`: more than 35% of the frame changed, usually someone close to the camera.
- `light`: a big change that never moved, such as a light switched on. It gets a CSV row but no picture.

Use `source` and `offset_s` to open the video at that moment.

Each file's time comes from the digits in its name (`2026-12-03_14-08-21.mp4`, `20261203140821.mp4`, `cam/2026/12/03/14-08-21.mp4`). Otherwise it is the file's modification time minus its duration; pass `--utc-offset -03:00` so those come out in local time. Files are processed in name order, and files that follow on in time are treated as one continuous recording.

## How it detects (and why light doesn't fool it)

1. ffmpeg decodes at 2 fps straight to 320x184 grayscale, on one thread and with deblocking skipped. That is the only expensive step.
2. The frame is cut into 8x8 blocks. Each block is compared with a background model by **structure, not brightness**:
   - Textured blocks use zero-mean normalized correlation, which cannot see gain or offset.
   - Flat blocks use mean difference after a local gain: the median brightness ratio of the 5x5 neighbourhood. A lamp lighting only one corner is still "the same room".
   - The noise threshold follows the sensor noise measured live, so dark, noisy nights do not trigger.
3. A block **changed** if it differs from the background. It **moves** if it also differs from the previous frame. A period needs `--min-moving` (3) frames with movement **in a burst**, each within 3 s of the previous one. So a light switching on (one jump, then still) is logged as `light`, and scattered flicker (dark areas popping in and out of black) is not a period.
4. A difference that stops moving joins the background after `--absorb` (10) seconds, e.g. a bag left on the table.
5. Blocks that flicker on their own (burned-in clocks, LEDs) are muted automatically. So are blocks busy most of a 2-hour window (a TV, trees in a window). `--mask x,y,w,h` mutes an area by hand.
6. Changes less than `--gap` (15) seconds apart form one period. Its picture is the full-resolution frame with the most moving area, cut from the original video.

## Tested

On the kitchen camera:
- **Synthetic light changes**, 5-minute clips of the empty kitchen with the change at 2:00: lamp on ×1.8, lamp off ×0.35, sunset fade, uneven lamp (left dark, right bright), grayscale night mode, exposure pumping every 7 s, and a light blinking every 30 s. Result: **0 periods** in every one.
- **Cat with two light steps:** the cat was found and boxed. The light steps joined its two visits into one period.
- **Dec 6** (24 h): 26 periods, all real (cats), none false. Of the 29 earlier events checked by eye, 27 are covered. The 2 missed are the cat sitting almost still at the water bowl, between two caught periods of the same visit.
- **Cost** of the static binaries on one 10-minute 720p file: 7.1 CPU-seconds (1.2% of one core for live footage), 37 MB peak memory.

## Not included (yet)

- **Live streams (RTSP):** record to segments first (`ffmpeg -rtsp_transport tcp -i rtsp://… -c copy -f segment …`) and point motionbox at the folder.
- **GPU decoding:** CPU decoding keeps the image small and portable.
- **Labels (person, cat):** a small detector could run on the pictures only.
