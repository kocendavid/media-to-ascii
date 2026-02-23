# Visual Effects Guide

Media-to-ASCII now supports colorful visual effects! Transform your ASCII art with vibrant colors and animations.

## Available Effects

### 1. **None** (Default)
Standard grayscale ASCII art
```bash
mediatoascii --video-path input.mp4 -o output.mp4 --effect none
```

### 2. **Rainbow** 🌈
Static rainbow gradient based on horizontal position
```bash
mediatoascii --video-path input.mp4 -o output.mp4 --effect rainbow
```
- Creates a horizontal rainbow gradient across the frame
- Colors transition smoothly from left to right
- Great for static images and artistic videos

### 3. **Pulsing Rainbow** 🌊
Animated rainbow that shifts and pulses over time
```bash
mediatoascii --video-path input.mp4 -o output.mp4 --effect pulsing-rainbow
```
- Rainbow colors shift continuously across frames
- Saturation pulses for a dynamic effect
- Perfect for music videos and energetic content

### 4. **Matrix** 💚
Classic Matrix movie effect with green on black
```bash
mediatoascii --video-path input.mp4 -o output.mp4 --effect matrix
```
- Green text on black background
- Brighter pixels = brighter green
- Instant cyberpunk aesthetic

### 5. **Heat Map** 🔥
Temperature-style gradient (blue → cyan → green → yellow → red)
```bash
mediatoascii --video-path input.mp4 -o output.mp4 --effect heatmap
```
- Dark areas appear blue (cold)
- Bright areas appear red (hot)
- Great for scientific visualizations

### 6. **Synthwave** 🌆
Retro 1980s aesthetic with pink, purple, and cyan
```bash
mediatoascii --video-path input.mp4 -o output.mp4 --effect synthwave
```
- Vertical gradient from cyan to magenta
- Combines position and brightness for color
- Perfect for retro/vaporwave content

## Usage Examples

### CLI Examples

**Convert image with rainbow effect:**
```bash
mediatoascii --image-path photo.jpg -o rainbow.png --effect rainbow
```

**Live camera feed with Matrix effect:**
```bash
mediatoascii --camera-index 0 --effect matrix
```

**Video with pulsing rainbow at 30 FPS:**
```bash
mediatoascii --video-path input.mp4 -o output.mp4 --effect pulsing-rainbow --max-fps 30 --use-max-fps-for-output-video
```

**Combine with scale-down for performance:**
```bash
mediatoascii --video-path large-video.mp4 -o output.mp4 --effect synthwave --scale-down 2.0
```

### Web UI

1. Open the Tauri app
2. Select your input video or camera
3. Choose an effect from the dropdown:
   - None (Grayscale)
   - Rainbow
   - Pulsing Rainbow
   - Matrix (Green)
   - Heat Map
   - Synthwave
4. Click "Asciify"!

## Tips & Tricks

- **Performance**: Effects require per-character rendering, which is slower than grayscale. Use `--scale-down` to improve performance on large videos.

- **Temporal Effects**: `PulsingRainbow` is the only effect that animates over time. Other effects are position-based.

- **Camera Feeds**: All effects work with live camera feeds! Try `--camera-index 0 --effect matrix` for a real-time Matrix effect.

- **Combining Effects**: Effects replace the standard grayscale mode. The `--invert` flag affects background color but effects override text color.

## Technical Details

Effects are applied during the rendering phase:
- **Position-based**: Rainbow, Synthwave, Heat Map use pixel position for color
- **Temporal**: Pulsing Rainbow uses frame number to animate
- **Brightness-based**: All effects modulate color intensity based on pixel brightness

## Examples Gallery

### Rainbow Effect
Perfect for colorful, artistic conversions:
- Input: Colorful landscape photo
- Output: Rainbow gradient ASCII art

### Pulsing Rainbow
Dynamic and eye-catching:
- Input: Music video or animated content
- Output: Continuously shifting rainbow ASCII animation

### Matrix Effect
Cyberpunk and retro computing aesthetic:
- Input: Any video
- Output: Green terminal-style ASCII (like the Matrix movies!)

### Heat Map
Data visualization and scientific aesthetic:
- Input: Thermal images or any content
- Output: Temperature-gradient colored ASCII

### Synthwave
1980s retro aesthetic:
- Input: Retro content or landscapes
- Output: Pink/purple/cyan vaporwave ASCII art
