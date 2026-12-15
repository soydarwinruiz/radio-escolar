# Radio Escolar · 0.1.0

Prototipo de escritorio para Windows escrito en Rust. Automatiza timbres escolares, anuncios, cuñas y música local sin Internet.

## Uso
- Prueba el timbre a volumen bajo y verifica la salida predeterminada de Windows.
- En Horarios y cuñas, crea eventos por hora (HH:MM) y día de la semana. Los timbres pueden usar el sonido integrado.
- En Música aleatoria, crea franjas con inicio, fin, días y carpeta; incluye subcarpetas. MP3, WAV, FLAC y OGG. Sin repetición dentro de cada ciclo. Si coinciden franjas, se usa la primera.
- Guarda y aplica los cambios, prueba el audio y activa el modo automático.
- Mantén Windows despierto, el reloj correcto y la aplicación abierta. DETENER TODO desactiva la automatización y detiene la emisión.

Los timbres tienen prioridad sobre los anuncios, cuñas y música. La música se pausa y continúa si la franja sigue activa. No se reproducen eventos antiguos tras una suspensión. Los datos se guardan localmente y no se copian los archivos de audio en las copias JSON. No es un sistema de alarma de seguridad.

## Compilar
Instala Rust estable y Visual Studio Build Tools con desarrollo de escritorio C++ y Windows SDK. Ejecuta `cargo test --all-targets` y `cargo build --release`, o usa compilar-windows.ps1. En GitHub Actions se generará un ZIP portable para Windows x64 si las pruebas y la compilación pasan.

La primera versión es experimental; comprueba en el PC real el sonido, horarios, interrupciones, persistencia y parada antes de conectarla a la megafonía. No incluye actualizador interno ni instalador firmado.
