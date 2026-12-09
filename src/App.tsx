import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { useState } from 'react';
import './App.css';
import { Button } from './components/ui/button';

function App() {
  const [dbPath, setDbPath] = useState('');

  const initDB = async () => {
    const path = await open({
      directory: true,
    });

    console.log(path);

    const final_path: string = await invoke('db_init', { dbPath: path });

    setDbPath(final_path);
  };

  const closeDB = async () => {
    const result = await invoke('db_close');
    console.log(result);

    setDbPath('');
  };

  return (
    <main className='bg-background h-screen w-screen'>
      <div className='flex h-full w-full flex-col items-center justify-center'>
        <h1> hi mak</h1>

        <p>Current DB: {dbPath}</p>

        <div className='flex w-full justify-evenly'>
          <Button onClick={initDB}>open</Button>
          <Button onClick={closeDB}>close</Button>
        </div>
      </div>
    </main>
  );
}

export default App;
