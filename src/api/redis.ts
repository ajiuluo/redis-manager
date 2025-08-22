import { invoke } from "@tauri-apps/api/core";

const redisApi = {
	async listKeys(id: number) {
		return await invoke<string[]>("command_keys", { id });
	},
  async getValue(id: number, key: string) {
    return await invoke<string>("command_get_value", { id, key });
  },
};

export default redisApi;
