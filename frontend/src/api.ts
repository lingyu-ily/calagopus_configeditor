import { axiosInstance } from "@/api/axios.ts";
import { z } from "zod";

const fileSchema = z.object({
  id: z.number(), game_id: z.number(), path: z.string(), name: z.string(),
  file_type: z.string(), description: z.string(),
});
const gameSchema = z.object({ id: z.number(), game_type: z.string(), game_name: z.string() });
const gameWithFilesSchema = gameSchema.extend({ files: z.array(fileSchema) });
export type ConfigFile = z.infer<typeof fileSchema>;
export type Game = z.infer<typeof gameWithFilesSchema>;
export type GameInput = Pick<Game, "game_type" | "game_name">;
export type FileInput = Pick<ConfigFile, "path" | "name" | "file_type" | "description">;

const adminBase = "/api/admin/extensions/ily.gfs.configeditor";
const serverBase = (uuid: string) => `/api/client/servers/${encodeURIComponent(uuid)}/extensions/ily.gfs.configeditor`;

export async function getGames(): Promise<Game[]> {
  const { data } = await axiosInstance.get(`${adminBase}/games`);
  return z.object({ games: z.array(gameWithFilesSchema) }).parse(data).games;
}
export async function saveGame(input: GameInput, id?: number): Promise<void> {
  if (id) await axiosInstance.put(`${adminBase}/games/${id}`, input);
  else await axiosInstance.post(`${adminBase}/games`, input);
}
export async function deleteGame(id: number): Promise<void> {
  await axiosInstance.delete(`${adminBase}/games/${id}`);
}
export async function saveFile(gameId: number, input: FileInput, id?: number): Promise<void> {
  if (id) await axiosInstance.put(`${adminBase}/files/${id}`, input);
  else await axiosInstance.post(`${adminBase}/games/${gameId}/files`, input);
}
export async function deleteFile(id: number): Promise<void> {
  await axiosInstance.delete(`${adminBase}/files/${id}`);
}
export async function detect(uuid: string) {
  const { data } = await axiosInstance.get(`${serverBase(uuid)}/detect`);
  return z.object({ game: gameSchema.nullable(), files: z.array(fileSchema) }).parse(data);
}
export async function readFile(uuid: string, id: number) {
  const { data } = await axiosInstance.get(`${serverBase(uuid)}/files/${id}`);
  return z.object({ file: fileSchema, content: z.string(), revision: z.string() }).parse(data);
}
export async function writeFile(uuid: string, id: number, content: string, expected_revision: string) {
  const { data } = await axiosInstance.put(`${serverBase(uuid)}/files/${id}`, { content, expected_revision });
  return z.object({ revision: z.string() }).parse(data);
}
