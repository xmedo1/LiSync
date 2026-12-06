<script lang="ts">
  import { app, call, waveform, type Lyrics } from "#lib/app.svelte.js";

  const BAR_WIDTH = 3;
  const BAR_GAP = 2;
  const MAX_BAR_HEIGHT = 0.95;
  // Must match PEAKS_PER_SECOND in lisync-core/src/waveform.rs
  const PEAKS_PER_SECOND = 100;
  const LOUDEST_WINDOW = PEAKS_PER_SECOND / 10;
  const RULER_HEIGHT = 16;
  const TICK_STEPS = [0.1, 0.2, 0.5, 1, 2, 5, 10, 15, 30, 60, 120];
  const MIN_TICK_GAP = 70;

  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);

  const loudest = $derived(loudestWindow(waveform.peaks));

  $effect(() => {
    if (canvas) {
      draw(canvas, waveform.peaks, app.seconds, app.lyrics, width, height);
    }
  });

  function draw(
    canvas: HTMLCanvasElement,
    peaks: number[],
    seconds: number,
    lyrics: Lyrics,
    width: number,
    height: number,
  ) {
    const scale = window.devicePixelRatio;
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
    const context = canvas.getContext("2d");
    if (!context || peaks.length === 0) {
      return;
    }
    context.scale(scale, scale);
    const duration = peaks.length / PEAKS_PER_SECOND;
    const waveHeight = height - RULER_HEIGHT;
    
    const bars = new Path2D();
    const count = Math.floor(width / (BAR_WIDTH + BAR_GAP));
    for (let bar = 0; bar < count; bar++) {
      const loudness = average(peaks, (bar * peaks.length) / count, ((bar + 1) * peaks.length) / count);
      const barHeight = Math.max(BAR_WIDTH, Math.min(1, loudness / loudest) * waveHeight * MAX_BAR_HEIGHT);
      bars.roundRect(bar * (BAR_WIDTH + BAR_GAP), (waveHeight - barHeight) / 2, BAR_WIDTH, barHeight, BAR_WIDTH / 2);
    }
    context.fillStyle = cssColor(canvas, "--wave");
    context.fill(bars);

    const playedX = (seconds / duration) * width;
    context.save();
    context.beginPath();
    context.rect(0, 0, playedX, waveHeight);
    context.clip();
    context.fillStyle = cssColor(canvas, "--wave-played");
    context.fill(bars);
    context.restore();

    const accent = cssColor(canvas, "--accent");
    const text = cssColor(canvas, "--text");
    context.font = "10px sans-serif";
    lyrics.lines.forEach((line, index) => {
      if (line.seconds === null) {
        return;
      }
      const x = Math.round((line.seconds / duration) * width);
      context.fillStyle = index === lyrics.next ? text : accent;
      context.fillRect(x, 0, 1, waveHeight);
      context.fillText(String(index + 1), x + 3, 10);
    });

    context.fillStyle = cssColor(canvas, "--muted");
    drawRuler(context, duration, width, height);

    context.fillStyle = text;
    context.fillRect(Math.round(playedX) - 1, 0, 2, waveHeight);
  }

  function drawRuler(context: CanvasRenderingContext2D, duration: number, width: number, height: number) {
    let step = TICK_STEPS[TICK_STEPS.length - 1];
    for (const candidate of TICK_STEPS) {
      if ((candidate / duration) * width >= MIN_TICK_GAP) {
        step = candidate;
        break;
      }
    }
    for (let index = 0; index * step <= duration; index++) {
      const tick = index * step;
      const x = Math.round((tick / duration) * width);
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

  function seekTo(event: PointerEvent) {
    if (waveform.peaks.length === 0 || width === 0) {
      return;
    }
    const duration = waveform.peaks.length / PEAKS_PER_SECOND;
    call("seek_to", { seconds: (event.offsetX / width) * duration });
  }

  function average(peaks: number[], start: number, end: number): number {
    const first = Math.floor(start);
    const last = Math.max(Math.floor(end), first + 1);
    let sum = 0;
    for (let index = first; index < last; index++) {
      sum += peaks[index] ?? 0;
    }
    return sum / (last - first);
  }

  function loudestWindow(peaks: number[]): number {
    let loudest = 0;
    for (let start = 0; start < peaks.length; start += LOUDEST_WINDOW) {
      loudest = Math.max(loudest, average(peaks, start, Math.min(start + LOUDEST_WINDOW, peaks.length)));
    }
    return loudest > 0 ? loudest : 1;
  }
</script>

{#if app.song}
  <div class="waveform">
    <canvas
      bind:this={canvas}
      bind:clientWidth={width}
      bind:clientHeight={height}
      onpointerdown={seekTo}
    ></canvas>
  </div>
{/if}

<style>
  .waveform {
    padding: 0.75rem 1rem 0;
  }

  canvas {
    display: block;
    width: 100%;
    height: 7rem;
    border-radius: 0.6rem;
    background: var(--background);
    cursor: pointer;
  }
</style>