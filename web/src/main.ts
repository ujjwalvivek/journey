type GameInit = () => Promise<unknown>;

function nextPaint(): Promise<void> {
    return new Promise((resolve) => {
        requestAnimationFrame(() => {
            requestAnimationFrame(() => {
                window.setTimeout(resolve, 0);
            });
        });
    });
}

function gamepadButtonPressed(): boolean {
    if (!("getGamepads" in navigator)) return false;
    try {
        for (const pad of navigator.getGamepads()) {
            if (pad && pad.buttons.some((button) => button.pressed || button.value > 0.5)) {
                return true;
            }
        }
    } catch {
        //? getGamepads() can be unavailable outside a secure context.
    }
    return false;
}

function hasConnectedGamepad(): boolean {
    if (!("getGamepads" in navigator)) return false;
    try {
        return Array.from(navigator.getGamepads()).some((pad) => pad !== null);
    } catch {
        return false;
    }
}

//? Wait for a key, a click or tap, or a gamepad button before loading the engine at all.
function waitForInput(): Promise<void> {
    const gateHint = document.getElementById("gate-hint");

    const setHint = () => {
        if (!gateHint) return;
        gateHint.textContent = hasConnectedGamepad()
            ? "Gamepad connected: press a button, any key, or click."
            : "Press any key, click, or connect a gamepad.";
    };
    setHint();

    return new Promise((resolve) => {
        let done = false;
        let frame = 0;

        const finish = () => {
            if (done) return;
            done = true;
            window.removeEventListener("keydown", onKeyDown, true);
            window.removeEventListener("pointerdown", onPointer, true);
            window.removeEventListener("pointerup", onPointer, true);
            window.removeEventListener("gamepadconnected", setHint);
            window.removeEventListener("gamepaddisconnected", setHint);
            cancelAnimationFrame(frame);
            resolve();
        };

        const onKeyDown = (event: KeyboardEvent) => {
            if (event.repeat) return;
            finish();
        };

        //? Mouse, touch and pen all arrive as pointer events; only the primary button counts.
        //? Browsers count a mouse press as a user gesture on the way down, but a touch or
        //? pen only on the way up, so start on whichever one unlocks audio.
        const onPointer = (event: PointerEvent) => {
            if (event.button !== 0) return;
            const mouse = event.pointerType === "mouse";
            if ((event.type === "pointerdown") !== mouse) return;
            event.preventDefault();
            finish();
        };

        const poll = () => {
            if (done) return;
            if (gamepadButtonPressed()) {
                finish();
                return;
            }
            frame = requestAnimationFrame(poll);
        };

        window.addEventListener("keydown", onKeyDown, true);
        window.addEventListener("pointerdown", onPointer, true);
        window.addEventListener("pointerup", onPointer, true);
        window.addEventListener("gamepadconnected", setHint);
        window.addEventListener("gamepaddisconnected", setHint);
        requestAnimationFrame(poll);
    });
}

async function run() {
    const gate = document.getElementById("gate");
    if (gate) gate.hidden = true;

    const bootTitle = document.getElementById("title");
    const elapsedStrip = document.getElementById("elapsed-strip");

    const setText = (title: string) => {
        if (!bootTitle) return;
        bootTitle.textContent = title;
        bootTitle.dataset.text = title;
    };

    if (elapsedStrip && elapsedStrip.childElementCount === 0) {
        for (let seconds = 0; seconds <= 60; seconds++) {
            const line = document.createElement("span");
            line.textContent = `${seconds}s`;
            elapsedStrip.append(line);
        }
    }

    document.body.classList.remove("ready");
    document.body.classList.add("booting");
    setText("Loading engine...");
    await nextPaint();

    const firstFrameReady = new Promise<void>((resolve) => {
        window.addEventListener("journey:first-frame", () => resolve(), { once: true });
    });

    const urlParams = new URLSearchParams(window.location.search);
    const version = urlParams.get("v");

    try {
        let init: GameInit;

        if (version) {
            const cdnUrl = `https://cdn.jsdelivr.net/npm/@ujjwalvivek/journey-engine@${version}/game.js`;
            const module = await import(/* @vite-ignore */ cdnUrl);
            init = module.default as GameInit;
        } else {
            const module = await import("../../game/pkg/game.js");
            init = module.default as GameInit;
        }

        setText("Initializing Engine");
        await nextPaint();
        await init();

        setText("Preparing world");

        const panels = Promise.all([
            import("./components/resonance/resonance.ts"),
            import("./components/cadence/cadence.ts"),
        ]);

        await firstFrameReady;
        const [{ setupResonancePanel }, { setupCadencePanel }] = await panels;
        setupResonancePanel();
        setupCadencePanel();

        setText("Ready");

        window.setTimeout(() => {
            document.body.classList.add("ready");
        }, 400);
    } catch (error) {
        setText("Startup failed");
        console.error("Journey boot failed:", error);
    }
}

async function boot() {
    await waitForInput();
    await run();
}

void boot();
