# Radio Escolar · 0.2.1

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

Esta versión es preliminar; comprueba en el PC real el sonido, horarios, interrupciones, persistencia y parada antes de conectarla a la megafonía. No incluye actualizador interno ni instalador firmado.

## Novedades de 0.2.0
- Cabina renovada con estado de emisión, reloj, cuenta regresiva del próximo evento programado y vista previa de siete días.
- Reproductor con posición real, duración cuando el decodificador la proporciona, siguiente canción y canciones restantes del ciclo.
- Mezclador en directo con niveles independientes y guardado de volumen sin aplicar cambios pendientes de horarios.
- Temas oscuro y claro con preferencia persistente; navegación lateral y avisos de estado.
- Búsqueda y filtros por día y tipo de evento; franjas musicales filtrables; accesos de lunes a viernes y todos los días.
- Confirmación de eliminación y descarte; controles de emisión deshabilitados si no hay salida de audio.
- Historial con búsqueda y filtro de incidencias; exportación de todos los registros.
- Ctrl+S guarda programación; F8 detiene audio y automatización mientras la ventana tiene el foco.
- Antes de activar, guarda o descarta el borrador y verifica el dispositivo de audio. La escucha manual reemplaza temporalmente la franja musical, sin impedir los timbres.

## Correcciones de 0.2.1
- Se fija explícitamente la preferencia de tema de egui y se registran estilos completos claro y oscuro, independientemente del tema del sistema.
- Contraste, tipografía, márgenes, botones, colores e iconografía vectorial coherentes.
- Identidad propia en el icono de la ventana y del ejecutable.
- Configuración de escala 85 %, 100 %, 110 % y 125 %, guardada localmente.
- Activación automática deshabilitada si la programación está vacía o hay cambios pendientes.
- Pruebas de selección explícita de tema y preservación de ambos estilos.
