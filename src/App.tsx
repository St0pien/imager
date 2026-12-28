import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from '@/components/ui/accordion';
import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { invoke } from '@tauri-apps/api/core';
import { open as openFilePicker } from '@tauri-apps/plugin-dialog';
import { Folder, ImagePlus } from 'lucide-react';
import './App.css';
import { Badge } from './components/ui/badge';
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
} from './components/ui/card';
import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
} from './components/ui/input-group';
import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from './components/ui/resizable';
import FPSCounter from './components/utils/dev/fps-counter';
import { useDevThemeSwitch } from './lib/dev';
import { cn } from './lib/utils';

function App() {
  const dark = useDevThemeSwitch();

  const onClick = async () => {
    const path = await openFilePicker({
      directory: true,
    });

    try {
      const result = await invoke('pick_collection', { path });
      console.log('Selected', result);
    } catch (err: unknown) {
      console.log('Instance', typeof err);
      console.log(err);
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
    <main
      className={cn(
        'to-secondary flex h-screen w-screen bg-linear-to-b from-white',
        { dark: dark }
      )}
    >
      <ResizablePanelGroup>
        <ResizablePanel defaultSize='20%'>
          <div className='h-full w-full p-1 pr-0'>
            <div className='border-border bg-background h-full w-full rounded-lg border p-4'>
              <Accordion multiple>
                <AccordionItem>
                  <AccordionTrigger>Collection</AccordionTrigger>
                  <AccordionContent>
                    <div className='flex h-full w-full flex-col gap-4'>
                      <InputGroup className='cursor-pointer' onClick={onClick}>
                        <InputGroupInput
                          type='text'
                          disabled
                          placeholder='/home/st0pien/'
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
                          <div className='text-muted-foreground'>
                            Total Size:
                          </div>
                          <div className='font-bold'>200 MB</div>
                        </div>
                        <div className='flex justify-between'>
                          <div className='text-muted-foreground'>
                            Metadata Size:
                          </div>
                          <div className='font-bold'>20 MB</div>
                        </div>
                      </div>

                      <Button onClick={onImport}>
                        <ImagePlus />
                        Import Photos
                      </Button>
                    </div>
                  </AccordionContent>
                </AccordionItem>
                <AccordionItem>
                  <AccordionTrigger>Filename</AccordionTrigger>
                  <AccordionContent>
                    <Field>
                      <Input
                        className='focus-visible:ring-0'
                        type='text'
                        placeholder='Image-01.jpg'
                      />
                    </Field>
                  </AccordionContent>
                </AccordionItem>
                <AccordionItem>
                  <AccordionTrigger>Tag</AccordionTrigger>
                  <AccordionContent>
                    <Field>
                      <Input
                        className='focus-visible:ring-0'
                        type='text'
                        placeholder='Image-01.jpg'
                      />
                    </Field>
                  </AccordionContent>
                </AccordionItem>
              </Accordion>
            </div>
          </div>
        </ResizablePanel>
        <ResizableHandle withHandle className='bg-transparent' />
        <ResizablePanel>
          <div className='grid grid-cols-[repeat(auto-fill,--spacing(96))] justify-evenly gap-5'>
            {new Array(100).fill(0).map((_, id) => (
              <Card className='' key={id}>
                <div className=''>
                  <img src='https://imgs.search.brave.com/DV_c3WnLuX1m_2MgFadr6tlQobpFXdwqvPoyaNQcBJc/rs:fit:500:0:1:0/g:ce/aHR0cHM6Ly90NC5m/dGNkbi5uZXQvanBn/LzE1LzgwLzgyLzYx/LzM2MF9GXzE1ODA4/MjYxOTNfOTR6U2lJ/UW5MZG9XVnp2dkZO/bnlSbnhYVkRyTHNF/UkouanBn' />
                </div>
                <div className=''>
                  <CardHeader className='font-bold'>Image-01.jpg</CardHeader>
                  <CardContent>
                    <div>
                      <p>Size: 2 MB</p>
                    </div>
                  </CardContent>
                  <CardFooter>
                    <div className='flex'>
                      <Badge variant='outline'>#Grandpa</Badge>
                    </div>
                  </CardFooter>
                </div>
              </Card>
            ))}
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>

      <FPSCounter />
    </main>
  );
}

export default App;
