//? The panels lie over a game that is still being played: a click on one must not leave the
//? keys with it. Someone working it by keyboard (a click with no pointer) keeps them.
export function giveBackKeys(event?: MouseEvent) {
    if (event && event.detail === 0) return;
    //* After the browser has moved the focus itself.
    window.setTimeout(() => document.querySelector<HTMLCanvasElement>("canvas:not(section canvas)")?.focus(), 0);
}

//? Over the game's picture, not the bars beside it, and in the dots of the tuning panel: the
//? same sum as Tuning::show in game/src/panel.rs.
function overThePicture(panel: HTMLElement) {
    const fit = Math.min(innerWidth / 640, innerHeight / 360);
    const dots = window.devicePixelRatio || 1;
    const px = Math.max(1, Math.round((fit * dots) / 1.5)) / dots;
    panel.style.setProperty("--px", `${px}px`);
    panel.style.setProperty("--left", `${(innerWidth - 640 * fit) / 2}px`);
    panel.style.setProperty("--top", `${(innerHeight - 360 * fit) / 2}px`);
    panel.style.setProperty("--high", `${360 * fit}px`);
}

export function keepOverThePicture(panel: HTMLElement) {
    overThePicture(panel);
    window.addEventListener("resize", () => overThePicture(panel));
}
