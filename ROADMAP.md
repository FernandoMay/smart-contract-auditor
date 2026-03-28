# Hoja de Ruta del Proyecto: Herramienta de Auditoría de Contratos Inteligentes

Este documento describe la hoja de ruta para el desarrollo de la Herramienta de Auditoría de Contratos Inteligentes con IA y Fuzzing. Se divide en fases principales, cada una con hitos clave y una estimación de tiempo para su consecución, con el objetivo de alcanzar un Producto Mínimo Viable (MVP) y planificar futuras iteraciones.

## Fases del Proyecto

### Fase 1: Investigación y Diseño Inicial (1 mes)

*   **Hitos:**
    *   Análisis exhaustivo de vulnerabilidades comunes en contratos inteligentes Rust y Cairo.
    *   Investigación de herramientas de análisis estático y fuzzing existentes (ej. `cargo-fuzz`, Slither, Mythril).
    *   Definición de la arquitectura detallada del sistema y la interacción entre componentes.
    *   Selección de frameworks y librerías específicas para IA (modelos, NLP) y backend (Actix-web).
    *   Diseño de la base de datos de vulnerabilidades.

### Fase 2: Desarrollo del Motor de Análisis Estático (2 meses)

*   **Hitos:**
    *   Implementación del parser de código para Rust y Cairo.
    *   Desarrollo de reglas iniciales para la detección de patrones de vulnerabilidad conocidos.
    *   Creación de un sistema de reporte básico para los hallazgos del análisis estático.
    *   Integración con el sistema de gestión de archivos y proyectos.

### Fase 3: Integración de Fuzzing Básico (1.5 meses)

*   **Hitos:**
    *   Integración de una herramienta de fuzzing existente (ej. `cargo-fuzz` para Rust).
    *   Desarrollo de adaptadores para la generación de entradas de fuzzing para contratos Cairo.
    *   Implementación de un mecanismo para la ejecución y monitoreo de sesiones de fuzzing.
    *   Recolección y almacenamiento de resultados de fuzzing.

### Fase 4: Desarrollo del Módulo de IA (2 meses)

*   **Hitos:**
    *   Recopilación y preprocesamiento de datasets de contratos inteligentes vulnerables y seguros.
    *   Entrenamiento de modelos de Machine Learning/NLP para la identificación de patrones de vulnerabilidad.
    *   Desarrollo de la API del módulo de IA para interactuar con el backend.
    *   Implementación de la generación de casos de prueba inteligentes basados en IA para el fuzzing.

### Fase 5: Desarrollo del Backend (1.5 meses)

*   **Hitos:**
    *   Implementación de la API RESTful para la comunicación con el frontend y el módulo de IA.
    *   Gestión de usuarios y autenticación.
    *   Almacenamiento y recuperación de proyectos de auditoría y resultados.
    *   Orquestación del flujo de trabajo de auditoría (análisis estático -> fuzzing -> IA).
    *   Implementación de la base de datos de vulnerabilidades.

### Fase 6: Desarrollo del Frontend (2 meses)

*   **Hitos:**
    *   Diseño y desarrollo de la interfaz de usuario para la carga de contratos.
    *   Implementación de la visualización de resultados de auditoría (informes, gráficos).
    *   Configuración de auditorías y gestión de proyectos.
    *   Desarrollo de un dashboard para el seguimiento del estado de las auditorías.

### Fase 7: Pruebas y Despliegue del MVP (1 mes)

*   **Hitos:**
    *   Pruebas de integración de todos los componentes del sistema.
    *   Pruebas de seguridad y rendimiento.
    *   Despliegue inicial en un entorno de staging.
    *   Recopilación de feedback y corrección de errores críticos.
    *   Lanzamiento del Producto Mínimo Viable (MVP).

## Hitos Clave para el MVP

*   **Motor de Análisis Estático funcional:** Capaz de detectar al menos 5 tipos de vulnerabilidades comunes en Rust y Cairo.
*   **Fuzzing integrado:** Capaz de ejecutar fuzzing básico y reportar fallos.
*   **Módulo de IA básico:** Capaz de identificar patrones simples de vulnerabilidad y sugerir mejoras.
*   **Backend operativo:** API funcional para gestionar auditorías y usuarios.
*   **Frontend usable:** Interfaz para subir contratos, iniciar auditorías y ver informes básicos.

## Futuras Iteraciones

*   Integración CI/CD avanzada.
*   Soporte para más lenguajes de contratos inteligentes.
*   Mejora continua de los modelos de IA y las técnicas de fuzzing.
*   Funcionalidades de colaboración y gestión de equipos.
*   Reportes personalizables y exportables.
*   Base de datos de vulnerabilidades auto-actualizable.

**Estimación Total para MVP:** Aproximadamente 11-12 meses.
