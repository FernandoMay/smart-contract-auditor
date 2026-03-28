# Herramienta de Auditoría de Contratos Inteligentes con IA y Fuzzing

## Descripción del Proyecto

Este proyecto tiene como objetivo desarrollar una plataforma automatizada para la auditoría de seguridad de contratos inteligentes, enfocándose inicialmente en lenguajes como Rust (para Solana, Substrate) y Cairo (para Starknet). La herramienta integrará técnicas avanzadas de Inteligencia Artificial (IA) y fuzzing para identificar vulnerabilidades comunes, patrones de código inseguros y posibles exploits. El resultado será la generación de informes detallados con sugerencias de remediación, ofreciendo una solución eficiente y escalable para la seguridad en el ecosistema Web3.

La seguridad de los contratos inteligentes es un pilar fundamental en el desarrollo de aplicaciones descentralizadas, y la creciente complejidad de estos sistemas demanda herramientas de auditoría más sofisticadas que las manuales, que suelen ser costosas y lentas. Este proyecto busca capitalizar la experiencia en Rust y Cairo para abordar una necesidad crítica del mercado, mejorando la capacidad de detección de vulnerabilidades y la resiliencia de los contratos inteligentes.

## Arquitectura General

La arquitectura del sistema se compone de varios módulos interconectados, diseñados para trabajar de manera sinérgica en el proceso de auditoría:

*   **Frontend (TypeScript/Next.js):** Interfaz de usuario intuitiva para la interacción con la plataforma, permitiendo a los desarrolladores subir contratos, configurar auditorías y visualizar los resultados de manera clara y concisa.
*   **Backend (Rust/Actix-web):** Actúa como el orquestador central, gestionando las solicitudes del frontend, coordinando las tareas de auditoría entre el motor de análisis y el módulo de IA, y administrando la base de datos de vulnerabilidades.
*   **Módulo de IA (Python):** Responsable de aplicar técnicas de Machine Learning y Procesamiento de Lenguaje Natural para analizar el código fuente, identificar patrones de vulnerabilidad y generar casos de prueba inteligentes para el fuzzing.
*   **Motor de Análisis Estático y Fuzzing (Rust):** El corazón de la herramienta, encargado de realizar el análisis estático del código para identificar vulnerabilidades conocidas y malas prácticas, así como de ejecutar el fuzzing inteligente para descubrir comportamientos inesperados y exploits.

Para una descripción más detallada de la arquitectura, consulte el documento [ARCHITECTURE.md](./ARCHITECTURE.md).

## Configuración del Entorno (Setup)

Para configurar el entorno de desarrollo y ejecutar el proyecto, siga los siguientes pasos:

1.  **Clonar el Repositorio:**
    ```bash
    git clone https://github.com/your-username/smart-contract-auditor.git
    cd smart-contract-auditor
    ```

2.  **Configuración del Frontend:**
    Navegue al directorio `frontend` e instale las dependencias de Node.js:
    ```bash
    cd frontend
    pnpm install # o npm install / yarn install
    pnpm dev # para iniciar el servidor de desarrollo
    ```

3.  **Configuración del Backend:**
    Navegue al directorio `backend` e instale las dependencias de Rust:
    ```bash
    cd backend
    cargo build
    cargo run # para iniciar el servidor backend
    ```

4.  **Configuración del Módulo de IA:**
    Navegue al directorio `ai-module` e instale las dependencias de Python:
    ```bash
    cd ai-module
    pip install -r requirements.txt
    uvicorn main:app --reload # para iniciar el servidor de la API de IA
    ```

5.  **Configuración del Motor de Análisis Estático y Fuzzing:**
    Navegue al directorio `core-engine` e instale las dependencias de Rust:
    ```bash
    cd core-engine
    cargo build
    ```

## Hoja de Ruta (Roadmap)

El desarrollo del proyecto se guiará por una hoja de ruta clara, que incluye fases y hitos clave para alcanzar un Producto Mínimo Viable (MVP) y futuras iteraciones. Para más detalles sobre las fases del proyecto, los hitos y las estimaciones de tiempo, consulte el documento [ROADMAP.md](./ROADMAP.md).

## Contribución

¡Agradecemos las contribuciones! Por favor, consulte las guías de contribución y el código de conducta antes de empezar. Para reportar errores o sugerir nuevas características, utilice las [GitHub Issues](https://github.com/your-username/smart-contract-auditor/issues).

## Licencia

Este proyecto está bajo la Licencia MIT. Consulte el archivo `LICENSE` para más detalles.
