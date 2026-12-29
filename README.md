# Wallpaper Studio

A Windows desktop app for adapting images to your monitor resolution, exporting high-quality wallpapers, and applying them directly to the desktop.

Built with **Tauri 2**, **Rust**, **React 19**, **TypeScript**, and **Vite**.

## Features

- Import PNG, JPG, JPEG, WEBP, BMP, and AVIF images.
- Import images from a public URL.
- Detect and select connected monitors.
- Preserve image proportions with black, dominant-color, or custom fill.
- Stretch images to the target resolution.
- Extend images with a blurred background.
- Resize with Lanczos3 and optional sharpening.
- Export wallpapers as PNG.
- Keep a local export history.
- Apply an exported image as the Windows desktop wallpaper.
- Native Windows Acrylic transparency.

## Requirements

- Windows 10 version 1809 or later (Windows 11 recommended).
- Node.js and npm.
- Rust toolchain and the Tauri prerequisites for Windows.

## Development

Install dependencies:

```powershell
npm install
```

Run the desktop app in development mode:

```powershell
npm run tauri dev
```

Create a production build:

```powershell
npm run tauri build
```

The generated installers are placed under `src-tauri/target/release/bundle/`.

## Data and privacy

Image processing is performed locally. Imported images, exported wallpapers, and history are stored on the local device. When using URL import, the app accesses the public URL supplied by the user to retrieve the image.

## Project status

Wallpaper Studio is an early-stage project. Features and interface details may change.

## Author

**Alejandro Rodríguez Molina**

[GitHub — @AlejoAR11](https://github.com/AlejoAR11)
