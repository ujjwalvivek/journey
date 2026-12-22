import { ensureAudio as ensureSharedAudio } from "../shared-audio";
import { giveBackKeys, keepOverThePicture } from "../tool-panel";
import "../tool-panel.css";
import "./resonance.css";

const WAVEFORMS = ["Sine", "Square", "Saw", "Triangle", "Noise"] as const;
const PATCHES = [
    { label: "Kick", index: 0 },
    { label: "Snare", index: 1 },
    { label: "HiHat", index: 2 },
    { label: "Laser", index: 3 },
    { label: "Coin", index: 4 },
    { label: "Explosion", index: 5 },
] as const;

type ResonanceState = {
    context: AudioContext | null;
    node: AudioWorkletNode | null;
    ready: boolean;
    running: boolean;
    waveform: number;
    peak: number;
    phase: number;
};

type ResonanceControls = {
    panel: HTMLElement;
    power: HTMLButtonElement;
    close: HTMLButtonElement;
    scope: HTMLCanvasElement;
    frequency: HTMLInputElement;
    frequencyValue: HTMLOutputElement;
    gain: HTMLInputElement;
    gainValue: HTMLOutputElement;
    attack: HTMLInputElement;
    attackValue: HTMLOutputElement;
    decay: HTMLInputElement;
    decayValue: HTMLOutputElement;
    sustain: HTMLInputElement;
    sustainValue: HTMLOutputElement;
    release: HTMLInputElement;
    releaseValue: HTMLOutputElement;
    waveforms: HTMLDivElement;
    patches: HTMLDivElement;
    status: HTMLParagraphElement;
};

export function setupResonancePanel() {
    if (document.getElementById("resonance-panel")) {
        return;
    }

    const panel = document.createElement("section");
    panel.id = "resonance-panel";
    panel.hidden = true;
    panel.setAttribute("aria-label", "Resonance synth");
    panel.innerHTML = panelMarkup();
    document.body.append(panel);
    keepOverThePicture(panel);

    const controls = createControls(panel);
    const state = createState();

    populateButtonGroups(controls);
    initializeSliders(controls);
    wirePanelEvents(controls);
    controls.close.addEventListener("click", () => closePanel(controls));

    window.addEventListener("journey:open-resonance", () => openPanel(controls));
    window.addEventListener("keydown", (event) => {
        if (event.key === "Escape" && !controls.panel.hidden) {
            closePanel(controls);
        }
    });

    controls.power.addEventListener("click", async () => {
        try {
            const { context, node } = await ensureAudio(controls, state);
            await context.resume();
            setRunning(controls, state, !state.running);
            node.port.postMessage({ type: state.running ? "note-on" : "note-off" });
            setStatus(controls, state.running ? "Playing" : "Silent");
        } catch (error) {
            setStatus(controls, errorMessage(error), true);
        }
    });

    for (const control of sliderInputs(controls)) {
        control.addEventListener("input", () => {
            updateLabels(controls);
            sendParams(controls, state);
        });
    }

    controls.waveforms.addEventListener("click", (event) => {
        const target = event.target as Element | null;
        const button = target?.closest<HTMLButtonElement>("button[data-waveform]");
        if (!button) {
            return;
        }

        state.waveform = Number(button.dataset.waveform);
        for (const item of controls.waveforms.querySelectorAll("button")) {
            item.classList.toggle("active", item === button);
        }
        sendParams(controls, state);
    });

    controls.patches.addEventListener("click", async (event) => {
        const target = event.target as Element | null;
        const button = target?.closest<HTMLButtonElement>("button[data-patch]");
        if (!button) {
            return;
        }

        try {
            const { context, node } = await ensureAudio(controls, state);
            await context.resume();
            node.port.postMessage({ type: "trigger-patch", patch: Number(button.dataset.patch) });
            setStatus(controls, `Played ${button.textContent ?? "it"}`);
        } catch (error) {
            setStatus(controls, errorMessage(error), true);
        }
    });

    updateLabels(controls);
    drawScope(controls, state);
}

function slider(id: string, name: string, max: number, step: number, value: number, min = 0) {
    return `
        <label class="tool-control">
            <span>${name}</span>
            <output id="resonance-${id}-value"></output>
            <input id="resonance-${id}" type="range" min="${min}" max="${max}" step="${step}" value="${value}">
        </label>`;
}

function panelMarkup() {
    return `
        <div class="tool-head">
            <span>Synthesizer</span>
            <button id="resonance-close" class="tool-close" type="button" aria-label="Close the synthesizer">X</button>
        </div>
        <p id="resonance-status" class="tool-status">Silent</p>
        <button id="resonance-power" class="tool-power" type="button" aria-pressed="false">Start</button>
        <canvas id="resonance-scope" aria-label="Waveform"></canvas>
        <div class="tool-name">Wave</div>
        <div class="tool-buttons" id="resonance-waveforms" role="group" aria-label="Waveform"></div>
        <div class="tool-name">Tone</div>
        ${slider("frequency", "Frequency", 20000, 1, 440, 20)}
        ${slider("gain", "Gain", 1, 0.01, 0.5)}
        ${slider("attack", "Attack", 2000, 1, 10)}
        ${slider("decay", "Decay", 2000, 1, 50)}
        ${slider("sustain", "Sustain", 1, 0.01, 0.7)}
        ${slider("release", "Release", 3000, 1, 200)}
        <div class="tool-name">Sounds</div>
        <div class="tool-buttons" id="resonance-patches" role="group" aria-label="Sounds"></div>
    `;
}

function createControls(panel: HTMLElement): ResonanceControls {
    return {
        panel,
        power: requireElement("#resonance-power", panel),
        close: requireElement("#resonance-close", panel),
        scope: requireElement("#resonance-scope", panel),
        frequency: requireElement("#resonance-frequency", panel),
        frequencyValue: requireElement("#resonance-frequency-value", panel),
        gain: requireElement("#resonance-gain", panel),
        gainValue: requireElement("#resonance-gain-value", panel),
        attack: requireElement("#resonance-attack", panel),
        attackValue: requireElement("#resonance-attack-value", panel),
        decay: requireElement("#resonance-decay", panel),
        decayValue: requireElement("#resonance-decay-value", panel),
        sustain: requireElement("#resonance-sustain", panel),
        sustainValue: requireElement("#resonance-sustain-value", panel),
        release: requireElement("#resonance-release", panel),
        releaseValue: requireElement("#resonance-release-value", panel),
        waveforms: requireElement("#resonance-waveforms", panel),
        patches: requireElement("#resonance-patches", panel),
        status: requireElement("#resonance-status", panel),
    };
}

function createState(): ResonanceState {
    return {
        context: null,
        node: null,
        ready: false,
        running: false,
        waveform: 0,
        peak: 0,
        phase: 0,
    };
}

function populateButtonGroups(controls: ResonanceControls) {
    for (const label of WAVEFORMS) {
        const index = controls.waveforms.children.length;
        const button = document.createElement("button");
        button.type = "button";
        button.dataset.waveform = String(index);
        button.textContent = label;
        if (index === 0) {
            button.classList.add("active");
        }
        controls.waveforms.append(button);
    }

    for (const { label, index } of PATCHES) {
        const button = document.createElement("button");
        button.type = "button";
        button.dataset.patch = String(index);
        button.textContent = label;
        controls.patches.append(button);
    }
}

function initializeSliders(controls: ResonanceControls) {
    for (const input of sliderInputs(controls)) {
        addSliderChrome(input);
    }
}

function wirePanelEvents(controls: ResonanceControls) {
    for (const eventName of ["pointerdown", "pointerup", "click", "keydown", "keyup", "wheel"]) {
        controls.panel.addEventListener(eventName, (event) => event.stopPropagation());
    }
    controls.panel.addEventListener("click", giveBackKeys);
}

function openPanel(controls: ResonanceControls) {
    controls.panel.hidden = false;
    giveBackKeys();
}

function closePanel(controls: ResonanceControls) {
    controls.panel.hidden = true;
    giveBackKeys();
}

function setStatus(controls: ResonanceControls, message: string, isError = false) {
    controls.status.textContent = message;
    controls.status.classList.toggle("error", isError);
}

function params(controls: ResonanceControls, state: ResonanceState) {
    return {
        frequency: Number(controls.frequency.value),
        waveform: state.waveform,
        attackMs: Number(controls.attack.value),
        decayMs: Number(controls.decay.value),
        sustain: Number(controls.sustain.value),
        releaseMs: Number(controls.release.value),
        gain: Number(controls.gain.value),
    };
}

async function ensureAudio(controls: ResonanceControls, state: ResonanceState) {
    if (state.context && state.node) {
        return { context: state.context, node: state.node };
    }

    setStatus(controls, "Loading...");
    const { context, node } = await ensureSharedAudio();
    state.context = context;
    state.node = node;
    state.ready = true;

    node.port.start();
    node.port.addEventListener("message", (event: MessageEvent) => {
        const message = event.data as { type?: string; peak?: number };
        if (message.type === "meter") {
            state.peak = Number(message.peak ?? 0);
        }
    });

    setStatus(controls, "Ready");
    sendParams(controls, state);
    return { context, node };
}

function sendParams(controls: ResonanceControls, state: ResonanceState) {
    state.node?.port.postMessage({ type: "set", params: params(controls, state) });
}

function updateLabels(controls: ResonanceControls) {
    controls.frequencyValue.textContent = `${Number(controls.frequency.value).toFixed(0)} Hz`;
    controls.gainValue.textContent = `${Math.round(Number(controls.gain.value) * 100)}%`;
    controls.attackValue.textContent = `${Number(controls.attack.value).toFixed(0)} ms`;
    controls.decayValue.textContent = `${Number(controls.decay.value).toFixed(0)} ms`;
    controls.sustainValue.textContent = Number(controls.sustain.value).toFixed(2);
    controls.releaseValue.textContent = `${Number(controls.release.value).toFixed(0)} ms`;
}

function setRunning(controls: ResonanceControls, state: ResonanceState, running: boolean) {
    state.running = running;
    controls.power.classList.toggle("running", running);
    controls.power.textContent = running ? "Stop" : "Start";
    controls.power.setAttribute("aria-pressed", String(running));
}

function addSliderChrome(input: HTMLInputElement) {
    const wrapper = document.createElement("div");
    wrapper.className = "tool-slider";

    const track = document.createElement("div");
    track.className = "tool-track";

    const thumb = document.createElement("div");
    thumb.className = "tool-thumb";

    wrapper.append(track, thumb);
    input.after(wrapper);

    let dragging = false;

    const updateSliderPosition = () => {
        const min = Number(input.min) || 0;
        const max = Number(input.max) || 100;
        const value = Number(input.value) || 0;
        const fill = ((value - min) / (max - min)) * 100;
        wrapper.style.setProperty("--ratio", String(fill / 100));
        wrapper.style.setProperty("--at", `${fill}%`);
    };

    const handleInput = (clientX: number) => {
        const rect = wrapper.getBoundingClientRect();
        const x = clientX - rect.left;
        const fill = Math.max(0, Math.min(1, x / rect.width));
        const min = Number(input.min) || 0;
        const max = Number(input.max) || 100;
        input.value = String(min + fill * (max - min));
        input.dispatchEvent(new Event("input", { bubbles: true }));
        updateSliderPosition();
    };

    wrapper.addEventListener("pointerdown", (event) => {
        dragging = true;
        thumb.classList.add("dragging");
        wrapper.setPointerCapture(event.pointerId);
        handleInput(event.clientX);
    });

    wrapper.addEventListener("pointermove", (event) => {
        if (dragging) {
            handleInput(event.clientX);
        }
    });

    const stopDragging = (event: PointerEvent) => {
        if (!dragging) {
            return;
        }
        dragging = false;
        thumb.classList.remove("dragging");
        if (wrapper.hasPointerCapture(event.pointerId)) {
            wrapper.releasePointerCapture(event.pointerId);
        }
    };

    wrapper.addEventListener("pointerup", stopDragging);
    wrapper.addEventListener("pointercancel", stopDragging);
    input.addEventListener("input", updateSliderPosition);
    updateSliderPosition();
}

function waveformSample(t: number, waveform: number, phase: number) {
    if (waveform === 1) {
        return t < 0.5 ? 1 : -1;
    }
    if (waveform === 2) {
        return 2 * t - 1;
    }
    if (waveform === 3) {
        return 1 - 4 * Math.abs(Math.round(t - 0.25) - (t - 0.25));
    }
    if (waveform === 4) {
        return Math.sin((t * 97.13 + phase) * Math.PI * 2) * Math.sin(t * 311.7);
    }
    return Math.sin(t * Math.PI * 2);
}

//? Drawn in the panel's own dots, as the game is in its pixels.
function drawScope(controls: ResonanceControls, state: ResonanceState) {
    requestAnimationFrame(() => drawScope(controls, state));
    const canvas = controls.scope;
    const dot = parseFloat(controls.panel.style.getPropertyValue("--px")) || 1;
    const width = Math.floor(canvas.clientWidth / dot);
    const height = Math.floor(canvas.clientHeight / dot);
    const ctx = canvas.getContext("2d");
    if (width <= 0 || height <= 0 || !ctx) {
        return;
    }
    if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
    }

    ctx.clearRect(0, 0, width, height);
    ctx.fillStyle = "rgb(52, 36, 21)";
    ctx.fillRect(0, Math.floor(height / 2), width, 1);

    const amplitude = Math.max(0.08, state.running ? state.peak : 0.12);
    const cycles = Math.max(1, Math.min(8, Number(controls.frequency.value) / 220));
    ctx.fillStyle = state.running ? "rgb(252, 228, 162)" : "rgb(110, 84, 54)";
    let last: number | null = null;
    for (let x = 0; x < width; x += 1) {
        const t = (x / width) * cycles + state.phase;
        const sample = waveformSample(t - Math.floor(t), state.waveform, state.phase) * amplitude;
        const y = Math.round(height * 0.5 - sample * height * 0.42);
        const from = last ?? y;
        ctx.fillRect(x, Math.min(from, y), 1, Math.abs(from - y) + 1);
        last = y;
    }

    state.phase = (state.phase + 0.004) % 1;
    state.peak *= 0.94;
}

function sliderInputs(controls: ResonanceControls) {
    return [
        controls.frequency,
        controls.gain,
        controls.attack,
        controls.decay,
        controls.sustain,
        controls.release,
    ];
}

function requireElement<T extends Element>(selector: string, root: ParentNode = document): T {
    const element = root.querySelector<T>(selector);
    if (!element) {
        throw new Error(`Missing element: ${selector}`);
    }
    return element;
}

function errorMessage(error: unknown) {
    return error instanceof Error ? error.message : String(error);
}
