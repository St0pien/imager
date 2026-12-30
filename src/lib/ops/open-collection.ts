import { useMutation } from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';
import { activeCollectionPathQueryKey } from '../queries/collection-path';

const openCollectionCommand = 'pick_collection';

export function useOpenCollection() {
  return useMutation({
    mutationFn: async (path: string) => {
      return await invoke<string>(openCollectionCommand, { path });
    },

    onSuccess: (path, _args, _res, ctx) => {
      ctx.client.setQueryData([activeCollectionPathQueryKey], path);
    },
  });
}
