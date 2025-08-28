import { invoke } from "@tauri-apps/api/core";

const redisApi = {
  async listKeys(id: number, db: number) {
    return await invoke<string[]>("command_keys", { id, db });
  },
  async treeKeys(id: number, db: number) {
    return await invoke<any>("command_keys_tree", { id, db });
  },
  async getValue(id: number, db: number, key: string) {
    return await invoke<string>("command_get_value", { id, db, key });
  },
  async info(id: number) {
    return await invoke<any>("command_info", { id });
  },
};

export default redisApi;
