import {
  MutationCache,
  QueryCache,
  QueryClient,
  QueryClientProvider,
} from '@tanstack/react-query';
import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import { toast, Toaster } from './components/ui/toast';

function baseErrorHandler(error: Error) {
  if (typeof error === 'string') {
    toast.add({
      type: 'error',
      description: error,
    });
  } else {
    console.error(error);
  }
}

const queryClient = new QueryClient({
  queryCache: new QueryCache({
    onError: baseErrorHandler,
  }),

  mutationCache: new MutationCache({
    onError: baseErrorHandler,
  }),
});

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <App />
      <Toaster />
    </QueryClientProvider>
  </React.StrictMode>
);
