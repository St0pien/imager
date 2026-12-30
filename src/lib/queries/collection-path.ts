import { useQuery } from '@tanstack/react-query';
import { invoke } from '@tauri-apps/api/core';

export const activeCollectionPathQueryKey = 'get_active_collection_path';

export function useActiveCollectionPath() {
  return useQuery({
    queryKey: [activeCollectionPathQueryKey],
    queryFn: async () => {
      const path = await invoke<string | null>(activeCollectionPathQueryKey);

      return path;
    },
  });
}
