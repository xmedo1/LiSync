<script lang="ts">
  import { app, waveform } from "#lib/app.svelte.js";

  const BAR_WIDTH = 4;
  const BAR_GAP = 3;
  const MAX_BAR_HEIGHT = 0.8;

  let canvas: HTMLCanvasElement | undefined = $state();
  let width = $state(0);
  let height = $state(0);

  const loudest = $derived(waveform.peaks.reduce((a, b) => Math.max(a, b), 0.01));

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
    for (let bar = 0; bar < bars; bar++) {
      const peak = loudestBetween(peaks, (bar * peaks.length) / bars, ((bar + 1) * peaks.length) / bars);
      const barHeight = Math.max(BAR_WIDTH, (peak / loudest) * height * MAX_BAR_HEIGHT);
      context.beginPath();
      context.roundRect(bar * (BAR_WIDTH + BAR_GAP), (height - barHeight) / 2, BAR_WIDTH, barHeight, BAR_WIDTH / 2);
      context.fill();
    }
  }

  function loudestBetween(peaks: number[], start: number, end: number): number {
    let loudest = 0;
    for (let index = Math.floor(start); index < Math.max(end, start + 1); index++) {
      loudest = Math.max(loudest, peaks[index] ?? 0);
    }
    return loudest;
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