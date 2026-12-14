import { useEffect, useState } from 'react';

export function useDevThemeSwitch() {
  const [dark, setDark] = useState(false);

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key == '\\') {
        setDark(dark => !dark);
      }
    };
    window.addEventListener('keydown', handler);

    return () => {
      window.removeEventListener('keydown', handler);
    };
  }, []);

  return dark;
}
