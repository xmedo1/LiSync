<script lang="ts">
  import { app, call, outOfOrder, setTime, settings, waveform } from "#lib/app.svelte.js";
  import { Maximize2, ZoomIn, ZoomOut } from "@lucide/svelte";
  import { untrack } from "svelte";
  import { t } from "#lib/i18n/index.svelte.js";

  const BAR_WIDTH = 3;
  const BAR_GAP = 2;
  const MAX_BAR_HEIGHT = 0.95;
  // Distance between the points of the smooth outline
  const SMOOTH_STEP = 3;
  // Must match PEAKS_PER_SECOND in lisync-core/src/waveform.rs
  const PEAKS_PER_SECOND = 100;
  const LOUDEST_WINDOW = PEAKS_PER_SECOND / 10;
  const RULER_HEIGHT = 16;
  const TICK_STEPS = [0.1, 0.2, 0.5, 1, 2, 5, 10, 15, 30, 60, 120];
  const MIN_TICK_GAP = 70;
  // The most we zoom in: one peak takes this many pixels
  const MAX_PIXELS_PER_PEAK = 4;
  const BUTTON_ZOOM = 2;
  // One notch of a mouse wheel (deltaY = 100) zooms about 1.2 times
  const WHEEL_ZOOM_SPEED = 0.002;
  const DRAG_INTERVAL = 50;
  const MARKER_GRAB = 4;

  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);

  let viewStart = $state(0);
  let viewLength = $state(0);
  let dragging = false;
  let lastDrag = 0;
  let grabOffset = 0;
  let overMarker = $state(false);

  let marker: number | null = null;

  const duration = $derived(waveform.peaks.length / PEAKS_PER_SECOND);
  const loudest = $derived(loudestWindow(waveform.peaks));
  const minViewLength = $derived(
    Math.min(duration, width / (MAX_PIXELS_PER_PEAK * PEAKS_PER_SECOND)),
  );

  $effect(() => {
    void settings.theme;
    void settings.accent;
    if (canvas) {
      draw(canvas);
    }
  });

  $effect(() => {
    void waveform.peaks;
    viewStart = 0;
    viewLength = duration;
  });

  $effect(() => {
    const seconds = app.seconds;
    untrack(() => {
      if (seconds < viewStart || seconds > viewStart + viewLength) {
        setView(seconds, viewLength);
      }
    });
  });

  $effect(() => {
    if (canvas) {
      draw(canvas);
    }
  });

  function clamp(value: number, min: number, max: number): number {
    return Math.min(max, Math.max(min, value));
  }

  function timeToX(seconds: number): number {
    return viewLength === 0 ? 0 : ((seconds - viewStart) / viewLength) * width;
  }

  function xToTime(x: number): number {
    return viewStart + (x / width) * viewLength;
  }

  function setView(start: number, length: number) {
    const visible = clamp(length, minViewLength, duration);
    viewLength = visible;
    viewStart = clamp(start, 0, duration - visible);
  }

  function zoomAround(time: number, factor: number) {
    const fraction = (time - viewStart) / viewLength;
    const length = viewLength * factor;
    setView(time - fraction * length, length);
  }

  function zoomButton(factor: number) {
    zoomAround(viewStart + viewLength / 2, factor);
  }

  function onWheel(event: WheelEvent) {
    if (duration === 0 || width === 0) {
      return;
    }
    event.preventDefault();
    if (event.ctrlKey) {
      zoomAround(xToTime(event.offsetX), Math.exp(event.deltaY * WHEEL_ZOOM_SPEED));
    } else {
      const pixels = event.deltaX + event.deltaY;
      setView(viewStart + (pixels / width) * viewLength, viewLength);
    }
  }

  function draw(canvas: HTMLCanvasElement) {
    const scale = window.devicePixelRatio;
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
    const context = canvas.getContext("2d");
    if (!context || waveform.peaks.length === 0) {
      return;
    }
    context.scale(scale, scale);
    const waveHeight = height - RULER_HEIGHT;

    let wave: Path2D;
    if (settings.waveform === "peaks") {
      wave = peaksPath(waveHeight);
    } else if (settings.waveform === "smooth") {
      wave = smoothPath(waveHeight);
    } else {
      wave = barsPath(waveHeight);
    }
    context.fillStyle = cssColor(canvas, "--wave");
    context.fill(wave);

    const playedX = timeToX(app.seconds);
    context.save();
    context.beginPath();
    context.rect(0, 0, Math.max(0, playedX), waveHeight);
    context.clip();
    context.fillStyle = cssColor(canvas, "--wave-played");
    context.fill(wave);
    context.restore();

    const accent = cssColor(canvas, "--accent");
    const text = cssColor(canvas, "--text");
    const error = cssColor(canvas, "--error");
    const early = outOfOrder(app.lyrics.lines);
    context.font = "10px sans-serif";
    app.lyrics.lines.forEach((line, index) => {
      if (line.seconds === null) {
        return;
      }
      const x = Math.round(timeToX(line.seconds));
      if (x < 0 || x > width) {
        return;
      }
      if (index === app.lyrics.next) {
        context.fillStyle = text;
      } else if (early[index]) {
        context.fillStyle = error;
      } else {
        context.fillStyle = accent;
      }
      context.fillRect(x, 0, 1, waveHeight);
      context.fillText(String(index + 1), x + 3, 10);
    });

    context.fillStyle = cssColor(canvas, "--muted");
    drawRuler(context);

    context.fillStyle = text;
    context.fillRect(Math.round(playedX) - 1, 0, 2, waveHeight);
  }

  // The times of the peaks between two x positions
  function peakRange(x: number, toX: number): [number, number] {
    return [xToTime(x) * PEAKS_PER_SECOND, xToTime(toX) * PEAKS_PER_SECOND];
  }

  // Rounded bars, as tall as the music is loud
  function barsPath(waveHeight: number): Path2D {
    const path = new Path2D();
    for (let x = 0; x < width; x += BAR_WIDTH + BAR_GAP) {
      const loudness = average(waveform.peaks, ...peakRange(x, x + BAR_WIDTH + BAR_GAP));
      const barHeight = Math.max(
        BAR_WIDTH,
        Math.min(1, loudness / loudest) * waveHeight * MAX_BAR_HEIGHT,
      );
      path.roundRect(x, (waveHeight - barHeight) / 2, BAR_WIDTH, barHeight, BAR_WIDTH / 2);
    }
    return path;
  }

  // The real shape of the sound: one pixel wide line from the lowest to the highest point
  function peaksPath(waveHeight: number): Path2D {
    const path = new Path2D();
    const middle = waveHeight / 2;
    for (let x = 0; x < width; x++) {
      const [lowest, highest] = extremes(waveform.peaks, ...peakRange(x, x + 1));
      const top = middle - highest * middle;
      const bottom = middle - lowest * middle;
      path.rect(x, top, 1, Math.max(1, bottom - top));
    }
    return path;
  }

  // A soft outline of the loudness, mirrored around the middle
  function smoothPath(waveHeight: number): Path2D {
    const middle = waveHeight / 2;
    const xs: number[] = [];
    const heights: number[] = [];
    for (let x = 0; x <= width; x += SMOOTH_STEP) {
      const loudness = average(waveform.peaks, ...peakRange(x, x + SMOOTH_STEP));
      xs.push(x);
      heights.push(Math.max(0.5, Math.min(1, loudness / loudest) * middle * MAX_BAR_HEIGHT));
    }
    const path = new Path2D();
    path.moveTo(xs[0], middle - heights[0]);
    for (let index = 1; index < xs.length; index++) {
      const between = (xs[index - 1] + xs[index]) / 2;
      const level = (heights[index - 1] + heights[index]) / 2;
      path.quadraticCurveTo(xs[index - 1], middle - heights[index - 1], between, middle - level);
    }
    for (let index = xs.length - 1; index > 0; index--) {
      const between = (xs[index - 1] + xs[index]) / 2;
      const level = (heights[index - 1] + heights[index]) / 2;
      path.quadraticCurveTo(xs[index], middle + heights[index], between, middle + level);
    }
    path.closePath();
    return path;
  }

  function drawRuler(context: CanvasRenderingContext2D) {
    let step = TICK_STEPS[TICK_STEPS.length - 1];
    for (const candidate of TICK_STEPS) {
      if ((candidate / viewLength) * width >= MIN_TICK_GAP) {
        step = candidate;
        break;
      }
    }
    for (let index = Math.ceil(viewStart / step); index * step <= viewStart + viewLength; index++) {
      const tick = index * step;
      const x = Math.round(timeToX(tick));
      context.fillRect(x, height - RULER_HEIGHT, 1, 4);
      context.fillText(tickLabel(tick, step), x + 3, height - 3);
    }
  }

  function tickLabel(seconds: number, step: number): string {
    const minutes = Math.floor(seconds / 60);
    const rest = Math.floor(seconds % 60);
    const label = `${minutes}:${String(rest).padStart(2, "0")}`;
    return step < 1 ? `${label}.${Math.floor(seconds * 10) % 10}` : label;
  }

  function cssColor(element: HTMLElement, variable: string): string {
    element.style.color = `var(${variable})`;
    return getComputedStyle(element).color;
  }

  function startDrag(event: PointerEvent) {
    if (!canvas || duration === 0 || width === 0) {
      return;
    }
    canvas.setPointerCapture(event.pointerId);
    dragging = true;
    marker = markerAt(event.offsetX);
    if (marker === null) {
      grabOffset = 0;
      dragTo(event);
    } else {
      grabOffset = event.offsetX - timeToX(app.lyrics.lines[marker].seconds ?? 0);
      void call("checkpoint");
    }
  }

  function drag(event: PointerEvent) {
    if (!dragging) {
      overMarker = markerAt(event.offsetX) !== null;
    } else if (performance.now() - lastDrag >= DRAG_INTERVAL) {
      dragTo(event);
    }
  }

  function endDrag(event: PointerEvent) {
    if (dragging) {
      dragging = false;
      dragTo(event);
      marker = null;
    }
  }

  function dragTo(event: PointerEvent) {
    const seconds = xToTime(clamp(event.offsetX - grabOffset, 0, width));
    lastDrag = performance.now();
    if (marker === null) {
      app.seconds = seconds;
      void call("seek_to", { seconds });
    } else {
      void setTime(marker, seconds);
    }
  }

  function markerAt(x: number): number | null {
    let closest: number | null = null;
    let closestDistance = MARKER_GRAB;
    for (const [index, line] of app.lyrics.lines.entries()) {
      if (line.seconds === null) {
        continue;
      }
      const distance = Math.abs(timeToX(line.seconds) - x);
      if (distance <= closestDistance) {
        closest = index;
        closestDistance = distance;
      }
    }
    return closest;
  }

  function average(peaks: [number, number][], start: number, end: number): number {
    const first = Math.floor(start);
    const last = Math.max(Math.floor(end), first + 1);
    let sum = 0;
    for (let index = first; index < last; index++) {
      const [lowest, highest] = peaks[index] ?? [0, 0];
      sum += (highest - lowest) / 2;
    }
    return sum / (last - first);
  }

  function extremes(peaks: [number, number][], start: number, end: number): [number, number] {
    const first = Math.floor(start);
    const last = Math.max(Math.floor(end), first + 1);
    let lowest = 0;
    let highest = 0;
    for (let index = first; index < last; index++) {
      const [low, high] = peaks[index] ?? [0, 0];
      lowest = Math.min(lowest, low);
      highest = Math.max(highest, high);
    }
    return [lowest, highest];
  }

  function loudestWindow(peaks: [number, number][]): number {
    let loudest = 0;
    for (let start = 0; start < peaks.length; start += LOUDEST_WINDOW) {
      loudest = Math.max(
        loudest,
        average(peaks, start, Math.min(start + LOUDEST_WINDOW, peaks.length)),
      );
    }
    return loudest > 0 ? loudest : 1;
  }
</script>

{#if app.song}
  <div class="waveform">
    <div class="zoom">
      <button
        onclick={() => zoomButton(1 / BUTTON_ZOOM)}
        disabled={viewLength <= minViewLength}
        aria-label={t("zoomIn")}
        title={t("zoomIn")}
      >
        <ZoomIn />
      </button>
      <button
        onclick={() => zoomButton(BUTTON_ZOOM)}
        disabled={viewLength >= duration}
        aria-label={t("zoomOut")}
        title={t("zoomOut")}
      >
        <ZoomOut />
      </button>
      <button
        onclick={() => setView(0, duration)}
        disabled={viewLength >= duration}
        aria-label={t("wholeSong")}
        title={t("wholeSong")}
      >
        <Maximize2 />
      </button>
      <span class="hint"><kbd>Ctrl</kbd> {t("waveformHint")}</span>
    </div>
    <div class="area">
      <canvas
        class:marker={overMarker}
        bind:this={canvas}
        bind:clientWidth={width}
        bind:clientHeight={height}
        onpointerdown={startDrag}
        onpointermove={drag}
        onpointerup={endDrag}
        onpointercancel={endDrag}
        onwheel={onWheel}
      ></canvas>
      {#if waveform.loading}
        <span class="loading">{t("computingWaveform")}</span>
      {/if}
    </div>
  </div>
{/if}

<style>
  .waveform {
    padding: 0.75rem 1rem 0;
  }

  .zoom {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    margin-bottom: 0.4rem;
  }

  .zoom button {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    background: transparent;
  }

  .hint {
    margin-left: 0.5rem;
    color: var(--muted);
    font-size: 0.8rem;
  }

  .zoom :global(svg) {
    width: 1rem;
    height: 1rem;
  }

  canvas {
    display: block;
    width: 100%;
    height: 7rem;
    border-radius: 0.6rem;
    background: var(--background);
    cursor: pointer;
  }

  canvas.marker {
    cursor: ew-resize;
  }

  .area {
    position: relative;
  }

  .loading {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--muted);
    font-size: 0.85rem;
    pointer-events: none;
  }
</style>
