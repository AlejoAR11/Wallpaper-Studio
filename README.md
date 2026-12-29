# Wallpaper Studio

Aplicación de escritorio para Windows que adapta imágenes a la resolución de tu monitor y las convierte en fondos de pantalla listos para usar.

**Versión actual: 0.2.0** · Windows 10 (1809 o posterior) y Windows 11.

## Descargar e instalar

1. Abre la sección [Releases](https://github.com/AlejoAR11/Wallpaper-Studio/releases).
2. Descarga `Wallpaper.Studio_0.2.0_x64-setup.exe` (instalador recomendado) o el archivo `.msi`.
3. Ejecuta el instalador y sigue los pasos de Windows.
4. Abre **Wallpaper Studio** desde el menú Inicio.

Si Windows muestra una advertencia de SmartScreen, comprueba que descargaste el instalador desde este repositorio oficial. Esta versión aún no está firmada digitalmente.

## Qué puedes hacer

- Abrir imágenes PNG, JPG, JPEG, WEBP, BMP y AVIF desde tu equipo.
- Importar una imagen desde un enlace público.
- Detectar y elegir el monitor de destino.
- Mantener las proporciones, estirar la imagen o crear un fondo desenfocado.
- Elegir relleno negro, color dominante o un color personalizado.
- Ampliar imágenes con Lanczos3 y ajustar la nitidez.
- Exportar el resultado en PNG.
- Consultar el historial local de exportaciones.
- Aplicar el resultado directamente como fondo de Windows.

## Privacidad

El procesamiento de imágenes se realiza localmente. Las imágenes importadas, los wallpapers exportados y el historial permanecen en el equipo. Al importar desde un enlace, la aplicación accede a la URL pública que hayas proporcionado para descargar la imagen.

## Compilar desde el código fuente

Requisitos: Node.js, npm, Rust y los prerrequisitos de Tauri para Windows.

```powershell
npm install
npm run tauri dev
npm run tauri build
```

Los instaladores se generan en `src-tauri/target/release/bundle/`.

## Tecnologías

Tauri 2 · Rust · React 19 · TypeScript · Vite.

## Autor

**Alejandro Rodríguez Molina** · [GitHub @AlejoAR11](https://github.com/AlejoAR11)
