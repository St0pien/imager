import { useOpenCollection } from '@/lib/ops/open-collection';
import { useActiveCollectionPath } from '@/lib/queries/collection-path';
import { invoke } from '@tauri-apps/api/core';
import { open as openFilePicker } from '@tauri-apps/plugin-dialog';
import { Folder, ImagePlus } from 'lucide-react';
import { Button } from '../ui/button';
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
} from '../ui/input-group';

export default function CollectionPanel() {
  const { data: activeCollecionPath } = useActiveCollectionPath();
  const { mutate: openCollectionCommand } = useOpenCollection();

  const onCollectionOpen = async () => {
    const path = await openFilePicker({
      directory: true,
    });

    if (path !== null) {
      openCollectionCommand(path);
    }
  };

  const onImport = async () => {
    const paths = await openFilePicker({
      multiple: true,
    });

    try {
      await invoke('import_images', { paths });
    } catch (err: unknown) {
      console.log('Instance', typeof err);
      console.log(err);
    }
  };

  return (
    <div className='flex h-full w-full flex-col gap-4'>
      <InputGroup className='cursor-pointer' onClick={onCollectionOpen}>
        <InputGroupInput // TODO: Replace with custom div for better behavior
          type='text'
          disabled
          className='text-foreground'
          placeholder='<Pick Collection>'
          value={activeCollecionPath ?? ''}
        />
        <InputGroupAddon align='inline-end'>
          <Folder />
        </InputGroupAddon>
      </InputGroup>

      <div className='flex flex-col gap-2'>
        <div className='flex justify-between'>
          <div className='text-muted-foreground'>Images:</div>
          <div className='font-bold'>2300</div>
        </div>
        <div className='flex justify-between'>
          <div className='text-muted-foreground'>Active:</div>
          <div className='font-bold'>800</div>
        </div>
        <div className='flex justify-between'>
          <div className='text-muted-foreground'>Total Size:</div>
          <div className='font-bold'>200 MB</div>
        </div>
        <div className='flex justify-between'>
          <div className='text-muted-foreground'>Metadata Size:</div>
          <div className='font-bold'>20 MB</div>
        </div>
      </div>

      <Button onClick={onImport}>
        <ImagePlus />
        Import Photos
      </Button>
    </div>
  );
}
