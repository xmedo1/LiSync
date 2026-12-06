<script lang="ts">
  import { app, waveform } from "#lib/app.svelte.js";

  const BAR_WIDTH = 3;
  const BAR_GAP = 2;
  const MAX_BAR_HEIGHT = 0.95;
  const LOUDEST_WINDOW = 10;

  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);

  const loudest = $derived(loudestWindow(waveform.peaks));

  $effect(() => {
    if (canvas) {
      draw(canvas, waveform.peaks, width, height);
    }
  });

  function draw(canvas: HTMLCanvasElement, peaks: number[], width: number, height: number) {
    const scale = window.devicePixelRatio;
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
    const context = canvas.getContext("2d");
    if (!context || peaks.length === 0) {
      return;
    }
    context.scale(scale, scale);
    context.fillStyle = getComputedStyle(canvas).getPropertyValue("--wave");

    const bars = Math.floor(width / (BAR_WIDTH + BAR_GAP));
    context.beginPath();
    for (let bar = 0; bar < bars; bar++) {
      const loudness = average(peaks, (bar * peaks.length) / bars, ((bar + 1) * peaks.length) / bars);
      const barHeight = Math.max(BAR_WIDTH, Math.min(1, loudness / loudest) * height * MAX_BAR_HEIGHT);
      context.roundRect(bar * (BAR_WIDTH + BAR_GAP), (height - barHeight) / 2, BAR_WIDTH, barHeight, BAR_WIDTH / 2);
    }
    context.fill();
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
    <canvas bind:this={canvas} bind:clientWidth={width} bind:clientHeight={height}></canvas>
  </div>
{/if}

<style>
  .waveform {
    padding: 0.75rem 1rem 0;
  }

  canvas {
    display: block;
    width: 100%;
    height: 6rem;
    border-radius: 0.6rem;
    background: var(--background);
  }
</style>