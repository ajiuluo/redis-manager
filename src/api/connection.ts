import { invoke } from "@tauri-apps/api/core";
import type { Connection } from "../types/connection";

const connectionApi = {
	async getConnections() {
		return await invoke<Connection[]>("command_get_connections");
	},
	async createConnection(conn: Connection) {
		return await invoke("command_create_connection", { conn });
	},
	async deleteConnection(id: number) {
		return await invoke("command_delete_connection", { id });
	},
	async updateConnection(conn: Connection) {
		return await invoke("command_update_connection", { conn });
	},
};

export default connectionApi;
