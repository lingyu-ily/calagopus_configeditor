import { Alert, Button, Group, Paper, Select, Stack, Table, Text, Textarea, TextInput, Title } from "@mantine/core";
import { useEffect, useState, type FormEvent } from "react";
import { httpErrorToHuman } from "@/api/axios.ts";
import * as api from "./api.ts";
import type { ConfigFile, FileInput, Game, GameInput } from "./api.ts";

const emptyGame: GameInput = { game_type: "", game_name: "" };
const emptyFile: FileInput = { path: "", name: "", file_type: "properties", description: "" };
const types = ["properties", "yaml", "yml", "ini", "toml", "cfg", "conf", "config", "json", "xml", "txt", "text", "env", "sh", "bash", "sql"];

export default function ConfigurationPage() {
  const [games, setGames] = useState<Game[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [gameDraft, setGameDraft] = useState<GameInput>(emptyGame);
  const [gameEditId, setGameEditId] = useState<number | undefined>();
  const [fileDraft, setFileDraft] = useState<FileInput>(emptyFile);
  const [fileEditId, setFileEditId] = useState<number | undefined>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const selected = games.find((game) => game.id === selectedId);

  const refresh = async () => {
    const next = await api.getGames();
    setGames(next);
    setSelectedId((current) => current && next.some((game) => game.id === current) ? current : next[0]?.id ?? null);
  };
  useEffect(() => { refresh().catch((reason) => setError(httpErrorToHuman(reason))); }, []);

  const run = async (work: () => Promise<void>) => {
    setBusy(true); setError(""); setNotice("");
    try { await work(); await refresh(); setNotice("已儲存設定。"); }
    catch (reason) { setError(httpErrorToHuman(reason)); }
    finally { setBusy(false); }
  };
  const editGame = (game: Game) => { setGameEditId(game.id); setGameDraft({ game_type: game.game_type, game_name: game.game_name }); };
  const editFile = (file: ConfigFile) => {
    setFileEditId(file.id);
    setFileDraft({ path: file.path, name: file.name, file_type: file.file_type, description: file.description });
  };
  const submitGame = (event: FormEvent) => {
    event.preventDefault();
    void run(async () => { await api.saveGame(gameDraft, gameEditId); setGameEditId(undefined); setGameDraft(emptyGame); });
  };
  const submitFile = (event: FormEvent) => {
    event.preventDefault();
    if (!selected) return;
    void run(async () => { await api.saveFile(selected.id, fileDraft, fileEditId); setFileEditId(undefined); setFileDraft(emptyFile); });
  };
  const removeGame = (game: Game) => {
    if (!window.confirm(`刪除「${game.game_name}」及其全部檔案定義？`)) return;
    void run(() => api.deleteGame(game.id));
  };
  const removeFile = (file: ConfigFile) => {
    if (!window.confirm(`刪除「${file.name}」的設定檔定義？伺服器上的檔案不會刪除。`)) return;
    void run(() => api.deleteFile(file.id));
  };

  return <Stack>
    <Title order={2}>Game Config Editor</Title>
    <Text c="dimmed">管理遊戲與設定檔定義。只有實際存在的檔案會顯示在伺服器頁面。</Text>
    {error && <Alert color="red">{error}</Alert>}
    {notice && <Alert color="green">{notice}</Alert>}
    <Group align="start" grow>
      <Paper withBorder p="md">
        <Stack>
          <Title order={4}>遊戲定義</Title>
          {games.length === 0 && <Text c="dimmed">尚無遊戲定義。</Text>}
          {games.map((game) => <Group key={game.id} justify="space-between" wrap="nowrap">
            <Button variant={game.id === selectedId ? "filled" : "subtle"} onClick={() => { setSelectedId(game.id); setFileDraft(emptyFile); setFileEditId(undefined); }}>
              {game.game_name} ({game.files.length})
            </Button>
            <Group gap="xs" wrap="nowrap">
              <Button size="xs" variant="light" onClick={() => editGame(game)}>編輯</Button>
              <Button size="xs" color="red" variant="light" disabled={busy} onClick={() => removeGame(game)}>刪除</Button>
            </Group>
          </Group>)}
          <form onSubmit={submitGame}><Stack gap="xs">
            <Title order={5}>{gameEditId ? "編輯遊戲" : "新增遊戲"}</Title>
            <TextInput label="識別碼" description="小寫英文、數字、連字號或底線" required maxLength={255} value={gameDraft.game_type}
              onChange={(event) => setGameDraft({ ...gameDraft, game_type: event.currentTarget.value })} />
            <TextInput label="顯示名稱" required maxLength={255} value={gameDraft.game_name}
              onChange={(event) => setGameDraft({ ...gameDraft, game_name: event.currentTarget.value })} />
            <Group><Button type="submit" loading={busy}>儲存遊戲</Button>{gameEditId && <Button variant="subtle" onClick={() => { setGameEditId(undefined); setGameDraft(emptyGame); }}>取消</Button>}</Group>
          </Stack></form>
        </Stack>
      </Paper>
      <Paper withBorder p="md">
        <Stack>
          <Title order={4}>設定檔 {selected ? `— ${selected.game_name}` : ""}</Title>
          {selected && <>
            {selected.files.length === 0 ? <Text c="dimmed">尚無設定檔。</Text> : <Table striped highlightOnHover>
              <Table.Thead><Table.Tr><Table.Th>名稱／路徑</Table.Th><Table.Th>格式</Table.Th><Table.Th>操作</Table.Th></Table.Tr></Table.Thead>
              <Table.Tbody>{selected.files.map((file) => <Table.Tr key={file.id}>
                <Table.Td><Text fw={500}>{file.name}</Text><Text size="xs" c="dimmed" style={{ overflowWrap: "anywhere" }}>{file.path}</Text></Table.Td>
                <Table.Td>{file.file_type}</Table.Td>
                <Table.Td><Group gap="xs"><Button size="xs" variant="light" onClick={() => editFile(file)}>編輯</Button>
                  <Button size="xs" color="red" variant="light" disabled={busy} onClick={() => removeFile(file)}>刪除</Button></Group></Table.Td>
              </Table.Tr>)}</Table.Tbody>
            </Table>}
            <form onSubmit={submitFile}><Stack gap="xs">
              <Title order={5}>{fileEditId ? "編輯設定檔" : "新增設定檔"}</Title>
              <TextInput label="相對路徑" description="相對於伺服器根目錄，不可使用 .. 或絕對路徑" required maxLength={1024} value={fileDraft.path}
                onChange={(event) => setFileDraft({ ...fileDraft, path: event.currentTarget.value })} />
              <TextInput label="顯示名稱" required maxLength={255} value={fileDraft.name}
                onChange={(event) => setFileDraft({ ...fileDraft, name: event.currentTarget.value })} />
              <Select label="檔案格式" data={types} required allowDeselect={false} value={fileDraft.file_type}
                onChange={(value) => setFileDraft({ ...fileDraft, file_type: value ?? "txt" })} />
              <Textarea label="說明" maxLength={4096} value={fileDraft.description}
                onChange={(event) => setFileDraft({ ...fileDraft, description: event.currentTarget.value })} />
              <Group><Button type="submit" loading={busy}>儲存設定檔</Button>{fileEditId && <Button variant="subtle" onClick={() => { setFileEditId(undefined); setFileDraft(emptyFile); }}>取消</Button>}</Group>
            </Stack></form>
          </>}
        </Stack>
      </Paper>
    </Group>
  </Stack>;
}
