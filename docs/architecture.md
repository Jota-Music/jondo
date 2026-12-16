# Arquitectura por conceptos

Cada concepto agrupa los tipos de negocio en `domain/`, los casos de uso en `app/` y la infraestructura en `views/`. Los módulos de Rust se declaran en los respectivos `mod.rs`.

| Concepto | Dominio | Aplicación | Infraestructura |
| --- | --- | --- | --- |
| `catalog` | Canciones, artistas, álbumes, identificadores, filtros y vídeo | Selección de fuente, búsquedas pendientes y clasificación de resultados | Páginas de búsqueda y detalle, carátulas, Spotify y YouTube |
| `library` | Listas locales y remotas, seguimiento, canales y usuarios con listas | Guardar, quitar, actualizar y reordenar | Estantería, tablas de filas, editor y páginas de listas |
| `player` | Cola, repetición y ediciones | Filtrar pistas, alternar reproducción y decidir cuándo reiniciar una pista | Controles, reproductor, audio y resolución de streams |
| `rooms` | Salas, roles, enlaces y mensajes | Guardar y ordenar salas, estimar el desfase del reloj y aceptar muestras | Panel, conexión al relay y aplicación de eventos |
| `settings` | Cuenta, configuración persistente e informes de sincronización | Programar copias y decidir si aceptar un resultado | Preferencias, sesiones, presencia, actualizaciones, copias y almacenamiento |

## Dependencias

El dominio mantiene los tipos y sus invariantes. Un caso de uso recibe datos y devuelve decisiones o actualiza el estado que recibe. Ambos pueden utilizar tipos públicos del dominio de otro concepto y utilidades de `shared/kernel`. Los módulos de infraestructura se encargan de las entidades GPUI, el trabajo asíncrono y los efectos externos.

Por ejemplo, `player/views/hooks/queue.rs` obtiene la tabla visible de una playlist. `player/app` descarta las pistas rotas y decide si alternar la reproducción o iniciar una lista. La comparación de canciones vive en `player/domain/queue.rs` porque la cola conoce las repeticiones y el orden aleatorio. El hook aplica la decisión en la entidad que ya mantiene la ventana.

## Recursos compartidos

`shared/` se organiza por recurso. Incluye componentes genéricos, tema, traducciones, utilidades de plataforma, navegador, criptografía, registro, rutas de almacenamiento y herramientas del núcleo. No importa conceptos ni la ventana.

Una tarjeta de playlist pertenece a `library/views`, aunque aparezca en varias pantallas. Los controles genéricos de los que se compone se encuentran en `shared/ui`. La ubicación de los datos se resuelve en `shared/storage`. La conversión de `Store` a `state.json`, la caché y el escritor común están en `settings/views/storage`, ya que trabajan con datos específicos de la aplicación.

## Composición

`shell/` conecta los servicios, las rutas, las tareas, los eventos y la ventana. Los componentes y hooks de los conceptos conservan referencias a `shell::views::App` y pueden reutilizar vistas de otros conceptos. La ventana mantiene las entidades y los manejadores existentes para conservar el foco, el desplazamiento y la identidad de los controles.

El aislamiento entre conceptos se aplica a los núcleos. Hay flujos que aún se coordinan desde la infraestructura, como la carga diferida de una playlist, los cambios de sesión y la reproducción sincronizada. Al modificar esos flujos, extraer las decisiones a `app` y mantener las llamadas a GPUI y a los proveedores en `views`.

## Verificación

- `cargo test --test architecture` comprueba la estructura y analiza con `syn` las rutas Rust en los núcleos y en los recursos compartidos. Incluye imports relativos, agrupados y reexportaciones. El análisis se realiza antes de expandir macros.
- `cargo test --lib` ejecuta pruebas de dominio, casos de uso, adaptadores y vistas.
- `cargo test` añade las pruebas de integración de la ventana, los gestos, el reordenamiento, los paneles y la persistencia. La prueba de fondo ambiental tiene un proceso propio para aislar su escritor.
- `cargo ndk -t arm64-v8a -P 26 check --lib` comprueba el código Rust específico de Android. La reproducción en segundo plano, los controles del sistema y la apariencia en dispositivo requieren verificación en el entorno gráfico correspondiente.
