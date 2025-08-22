export interface Connection {
	id?: number ;
	host?: string;
	port?: number | null;
	username?: string | null;
	password?: string | null;
	connectionName?: string | null;
	separator?: string;
}
