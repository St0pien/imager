import { useEffect, useState } from 'react';

export default function FPSCounter() {
  const [fps, setFps] = useState(0);

  useEffect(() => {
    let animId: number;
    let lastTime = 0;
    let frames = 0;

    const loop = (elapsedTime: number) => {
      frames++;

      if (elapsedTime - lastTime >= 1000) {
        setFps(Math.round((frames * 1000) / (elapsedTime - lastTime)));
        lastTime = elapsedTime;
        frames = 0;
      }

      animId = window.requestAnimationFrame(loop);
    };

    animId = window.requestAnimationFrame(loop);

    return () => {
      cancelAnimationFrame(animId);
    };
  }, []);

  return (
    <div className='absolute right-2 bottom-2 text-red-500'>FPS: {fps}</div>
  );
}
