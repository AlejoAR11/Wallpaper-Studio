# Wallpaper Studio

Aplicación de escritorio para Windows que adapta imágenes a la resolución de tu monitor, mejora su calidad y las convierte en fondos de pantalla listos para usar.

**Versión actual: 0.3.0** · Windows 10 (1809 o posterior) y Windows 11.

## Descargar e instalar

1. Abre la sección [Releases](https://github.com/AlejoAR11/Wallpaper-Studio/releases).
2. Descarga el instalador Windows x64 (.exe) recomendado o el archivo MSI.
3. Ejecuta el instalador y sigue los pasos de Windows.
4. Abre **Wallpaper Studio** desde el menú Inicio.

Si Windows muestra una advertencia de SmartScreen, comprueba que descargaste el instalador desde este repositorio oficial. Esta versión aún no está firmada digitalmente.

## Qué puedes hacer

- Abrir imágenes PNG, JPG, JPEG, WEBP, BMP y AVIF desde tu equipo.
- Importar una imagen desde un enlace público.
- Detectar y elegir el monitor de destino.
- Mantener las proporciones, estirar la imagen o crear un fondo desenfocado con opci?n para conservar la proporci?n original.
- Elegir relleno negro, color dominante o un color personalizado.
- **Superresolución IA con Real-ESRGAN:** reconstrucción de detalles y ampliación 4× para fotografías o ilustraciones.
- **Vectorización con VTracer:** convierte ilustraciones, logos y dibujos en curvas SVG y los rasteriza en alta resolución.
- Elegir el modelo de IA (fotografía o anime) y el preset de vectorización (poster, foto o blanco y negro).
- Usar Lanczos3 y enfoque clásico como método rápido y ligero.
- Exportar el resultado en PNG.
- Consultar el historial local de exportaciones.
- Aplicar el resultado directamente como fondo de Windows.

## Motores de mejora incluidos

- Real-ESRGAN NCNN Vulkan: ejecutable portátil y modelos locales. Usa la GPU compatible con Vulkan cuando está disponible; no requiere Python, CUDA ni conexión a un servicio de IA.
- VTracer 1.1: vectorización raster a SVG.
- Resvg: rasterización local del SVG para generar el wallpaper PNG.

Los motores y modelos se distribuyen dentro del instalador. El tamaño del instalador es mayor que el de versiones anteriores por incluir los pesos de IA. La superresolución reconstruye detalles plausibles y puede modificar texturas pequeñas; no recupera información original que no exista en la imagen. La vectorización puede simplificar colores y formas, especialmente en fotografías.

## Privacidad

El procesamiento de imágenes se realiza localmente. Las imágenes importadas, los wallpapers exportados y el historial permanecen en el equipo. Al importar desde un enlace, la aplicación accede a la URL pública que hayas proporcionado para descargar la imagen. Los motores de IA y vectorización no envían imágenes a servicios externos.

## Compilar desde el código fuente

Requisitos: Node.js, npm, Rust y los prerrequisitos de Tauri para Windows.

```powershell
npm install
npm run tauri dev
npm run tauri build
```

Los motores externos y sus modelos están en `src-tauri/resources/bin/` y se incluyen en los paquetes de Windows. Los instaladores se generan en `src-tauri/target/release/bundle/`.

## Tecnologías

Tauri 2 · Rust · React 19 · TypeScript · Vite · Real-ESRGAN · VTracer · resvg.

## Autor

**Alejandro Rodríguez Molina** · [GitHub @AlejoAR11](https://github.com/AlejoAR11)
