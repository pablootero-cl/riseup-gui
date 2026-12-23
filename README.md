# RiseUp VPN GUI

[Español](#español) · [English](#english)

## Español

**RiseUp VPN GUI** (`v0.1.0`) es un cliente gráfico **no oficial** para la VPN de **Riseup.net**, desarrollado en **Rust** con **egui**. Se conecta a los servidores VPN de Riseup a través de **OpenVPN** y está diseñado para el usuario que tiene problemas para conectarse desde la aplicación oficial de RiseUp VPN, o que no puede usarla.

> ⚠️ **Aplicación no oficial:** no fue creada por Riseup.net ni está afiliada a ella. Usa los servidores VPN públicos de Riseup de la misma forma que lo hace la aplicación oficial, pero con una interfaz propia y un diagnóstico de dependencias integrado.

### ¿Qué es una VPN? (la base)

Una **VPN** (*Red Privada Virtual*) es como un **túnel privado** entre tu computadora y un servidor remoto:

* Todo lo que haces en internet pasa por ese túnel, **cifrado** (difícil de leer por terceros).
* Tu proveedor de internet ve el túnel, pero **no ve qué haces dentro** de él.
* Las páginas ven la **dirección IP del servidor** (Riseup), no la tuya.

¿Para qué sirve?

* **Ocultar tu IP** y tu ubicación aproximada.
* **Saltarse bloqueos:** colegios, oficinas, hoteles o países que bloquean páginas o servicios.
* **Proteger el Wi-Fi público:** el cifrado del túnel evita que otros roboen lo que envías.

Riseup.net ofrece una VPN **gratuita y anónima** (no pide ni correo ni contraseña), ideal para periodismo y activismo, pero su aplicación oficial a veces falla al conectar: certificados caducos, problemas de red o de plataforma. Ahí entra esta aplicación.

### ¿Para quién es esta aplicación?

* Para quien **ya tiene cuenta en Riseup** o usa su VPN y la **aplicación oficial le da problemas** para conectar.
* Para quien quiere una forma **sencilla y visual** de conectar (botón **Conectar**) en lugar de configurar OpenVPN a mano.
* Para quien necesita **diagnosticar y arreglar** su instalación: la app detecta qué falta (OpenVPN, curl, privilegios, red) y ofrece **instalar lo que falta** con un clic.
* Funciona en **Linux y Windows**.

### Captura de pantalla

![Vista principal de RiseUp VPN GUI](assets/1.png)

### Características principales

* **Conexión en un clic:** elige la ciudad del servidor y pulsa **Conectar**; la aplicación descarga el certificado fresco, lanza OpenVPN y te muestra el estado en vivo (con IP pública de salida y PID del proceso).
* **Servidores oficiales en vivo:** la lista de ciudades se obtiene de la API pública de Riseup; el botón **Actualizar servidores** la refresca y la opción *Random* elige servidor por ti.
* **Transporte (cómo viaja el túnel):**
  * `TCP 80` — usa el mismo puerto que las páginas web normales: pasa por redes que solo permiten tráfico web.
  * `TCP 1194` — el puerto clásico de OpenVPN, el más compatible.
  * `UDP 1194` — variante más rápida, buena cuando la red no es muy restrictiva.
  * `UDP 53` — se disimula como tráfico DNS (el "catálogo de internet" de tu equipo): pasa por redes muy cerradas.
* **Cifrado:** usa cifrado **AES-256-GCM**, el estándar con el que trabaja la banca y los gobiernos; en la práctica, «muy seguro».
* **Keepalive:** envía señales periódicas de «¿sigues ahí?»; si el servidor no responde, OpenVPN **reconecta** solo. Valores como `10,5` significan: preguntar cada 10 segundos y dar por muerto al servidor tras 5 fallos.
* **Verbosidad del log:** controla cuánto detalle escribe el registro (`3` = detalle normal).
* **Renovar certificado:** los certificados de Riseup caducan; este botón descarga uno nuevo sin salir de la app.
* **Ver log:** muestra el registro de texto de la conexión, útil para depurar.
* **Diagnóstico con instalación:** ventana que comprueba OpenVPN, curl, privilegios y red, y ofrece **instalar** lo que falta con un botón.
* **Elevación de privilegios flexible:** conectar requiere administrador; la app usa **sudo** sin contraseña si está configurado, si no abre una **terminal** para pedirla (Linux) o muestra el **UAC** de Windows.
* **Tema oscuro** por defecto, con ayuda al pasar el ratón sobre cada control.

### Idioma de la aplicación

* **Español e inglés:** selector **IDIOMA** al pie del panel izquierdo.
* **Memoria del idioma:** la elección se guarda en `~/riseup/lang.txt` (en Windows: `%APPDATA%\riseup\lang.txt`); la app recuerda tu idioma para siempre hasta que lo cambies.
* **Español por defecto** en la primera ejecución.

### Compatibilidad y distribución

* **Linux (probado y funcional):** binario listo para ejecutar; requiere `openvpn` y `curl` en el sistema (el diagnóstico avisa si faltan).
* **Windows (binario cruzado):** ejecutable `riseup-gui.exe`; requiere **OpenVPN Community** instalado (el diagnóstico detecta `openvpn.exe` y curl) y elevación por UAC.
* **Datos compartidos:** la app usa la carpeta `~/riseup` (Linux) o `%APPDATA%\riseup` (Windows) para certificados, log e idioma; es la misma que usa el script `riseup.sh`.

### Descarga, compilación y uso

* **Descarga (Releases):** [Descargar desde GitHub Releases](https://github.com/pablootero-cl/riseup-gui/releases)
  * **Linux:** `riseup-gui-linux-x86_64.zip`
  * **Windows:** `riseup-gui-windows-x86_64.zip`

* **Compilación en Linux:**

```bash
cargo build --release
./target/release/riseup-gui
```

* **Windows (nativo):**

```powershell
cargo build --release
target\release\riseup-gui.exe
```

* **Windows (compilación cruzada desde Linux):**

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

### Requisitos

* **Linux:** toolchain de Rust (`cargo`/`rustc`), `openvpn`, `curl`, y una terminal (xfce4/gnome-terminal) para pedir la contraseña de sudo cuando no hay NOPASSWD.
* **Windows:** OpenVPN Community (que aporte `openvpn.exe`) y `curl`; el resto lo detecta e instala el botón **Instalar** del diagnóstico.

### Sobre su creación: 100 % inteligencia artificial

Esta aplicación fue construida **íntegramente por inteligencia artificial** mediante un **agente autónomo**: la única intervención humana fue un *prompt* (la instrucción inicial con la descripción de lo que se quería). No hubo edición manual de código por parte de una persona; el agente se encargó de diseñar, escribir, compilar, probar y corregir.

---

## English

**RiseUp VPN GUI** (`v0.1.0`) is an **unofficial** graphical client for the **Riseup.net** VPN, built in **Rust** with **egui**. It connects to Riseup's VPN servers through **OpenVPN** and is designed for the user who has trouble connecting from the official RiseUp VPN app, or who cannot use it.

> ⚠️ **Unofficial application:** not created by or affiliated with Riseup.net. It uses Riseup's public VPN servers the same way the official app does, but with its own interface and a built-in dependency diagnostic.

### What is a VPN? (the basics)

A **VPN** (*Virtual Private Network*) is like a **private tunnel** between your computer and a remote server:

* Everything you do on the internet goes through that tunnel, **encrypted** (hard for third parties to read).
* Your internet provider sees the tunnel, but **not what you do inside** it.
* Websites see the **server's IP address** (Riseup), not yours.

What is it good for?

* **Hiding your IP** and approximate location.
* **Bypassing blocks:** schools, offices, hotels, or countries that block pages or services.
* **Protecting public Wi-Fi:** the tunnel's encryption stops others from stealing what you send.

Riseup.net offers a **free and anonymous** VPN (no email or password required), ideal for journalism and activism, but its official app sometimes fails to connect: expired certificates, network or platform issues. That's where this app comes in.

### Who is this app for?

* For people who **already have a Riseup account** or use its VPN and whose **official app gives them connection problems**.
* For anyone who wants a **simple, visual way** to connect (the **Connect** button) instead of configuring OpenVPN by hand.
* For anyone who needs to **diagnose and fix** their installation: the app detects what's missing (OpenVPN, curl, privileges, network) and offers to **install it** with one click.
* It works on **Linux and Windows**.

### Screenshot

![RiseUp VPN GUI main view](assets/1.png)

### Core features

* **One-click connection:** pick the server city and press **Connect**; the app downloads a fresh certificate, launches OpenVPN, and shows live status (with public exit IP and process PID).
* **Live official servers:** the city list is fetched from Riseup's public API; the **Refresh servers** button updates it and the *Random* option picks a server for you.
* **Transport (how the tunnel travels):**
  * `TCP 80` — uses the same port as normal web pages: gets through networks that only allow web traffic.
  * `TCP 1194` — OpenVPN's classic port, the most compatible.
  * `UDP 1194` — the faster variant, good when the network isn't very restrictive.
  * `UDP 53` — disguises itself as DNS traffic (your machine's "internet phone book"): gets through very closed networks.
* **Encryption:** uses **AES-256-GCM** cipher, the standard banks and governments work with; in practice, "very secure".
* **Keepalive:** sends periodic "are you still there?" signals; if the server doesn't answer, OpenVPN **reconnects** on its own. Values like `10,5` mean: ask every 10 seconds and consider the server dead after 5 misses.
* **Log verbosity:** controls how much detail the log writes (`3` = normal detail).
* **Renew certificate:** Riseup certificates expire; this button downloads a new one without leaving the app.
* **View log:** shows the connection's text log, useful for debugging.
* **Diagnostic with install:** a window that checks OpenVPN, curl, privileges and network, and offers to **install** what's missing with a button.
* **Flexible privilege elevation:** connecting requires admin rights; the app uses passwordless **sudo** if configured, otherwise it opens a **terminal** to ask for it (Linux) or shows Windows' **UAC**.
* **Dark theme** by default, with hover help on every control.

### Application language

* **Spanish and English:** the **IDIOMA** selector at the bottom of the left panel.
* **Language memory:** the choice is saved to `~/riseup/lang.txt` (Windows: `%APPDATA%\riseup\lang.txt`); the app remembers your language forever until you change it.
* **Spanish by default** on first run.

### Compatibility & distribution

* **Linux (tested & working):** ready-to-run binary; requires `openvpn` and `curl` on the system (the diagnostic warns if they're missing).
* **Windows (cross-built binary):** `riseup-gui.exe` executable; requires **OpenVPN Community** installed (the diagnostic detects `openvpn.exe` and curl) and UAC elevation.
* **Shared data:** the app uses the `~/riseup` folder (Linux) or `%APPDATA%\riseup` (Windows) for certificates, log and language; the same one used by the `riseup.sh` script.

### Download, build, and usage

* **Download (Releases):** [Download from GitHub Releases](https://github.com/pablootero-cl/riseup-gui/releases)
  * **Linux:** `riseup-gui-linux-x86_64.zip`
  * **Windows:** `riseup-gui-windows-x86_64.zip`

* **Build on Linux:**

```bash
cargo build --release
./target/release/riseup-gui
```

* **Windows (native):**

```powershell
cargo build --release
target\release\riseup-gui.exe
```

* **Windows (cross-compiled from Linux):**

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

### Requirements

* **Linux:** Rust toolchain (`cargo`/`rustc`), `openvpn`, `curl`, and a terminal (xfce4/gnome-terminal) to ask for the sudo password when there's no NOPASSWD.
* **Windows:** OpenVPN Community (providing `openvpn.exe`) and `curl`; the rest is detected and installed by the diagnostic's **Install** button.

### About its creation: 100 % artificial intelligence

This application was built **entirely by artificial intelligence** through an **autonomous agent**: the only human intervention was a single *prompt* (the initial instruction describing what was wanted). There was no manual code editing by a person; the agent handled designing, writing, compiling, testing and fixing.