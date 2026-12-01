import { Alert, Button, Checkbox, Grid, Group, Paper, ScrollArea, SegmentedControl, Stack, Text, TextInput, Title } from "@mantine/core";
import { useEffect, useMemo, useState } from "react";
import ServerContentContainer from "@/elements/containers/ServerContentContainer.tsx";
import MonacoEditor from "@/elements/editors/MonacoEditor.tsx";
import { httpErrorToHuman } from "@/api/axios.ts";
import { useServerCan } from "@/plugins/usePermissions.ts";
import { useServerStore } from "@/stores/server.ts";
import * as api from "./api.ts";
import type { ConfigFile } from "./api.ts";
import { applyVisualEdit, parseVisual } from "./visual.ts";

function Content({ uuid, canWrite }: { uuid: string; canWrite: boolean }) {
  const [gameName, setGameName] = useState("");
  const [files, setFiles] = useState<ConfigFile[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [revision, setRevision] = useState("");
  const [saved, setSaved] = useState("");
  const [content, setContent] = useState("");
  const [mode, setMode] = useState<"visual" | "raw">("visual");
  const [search, setSearch] = useState("");
  const [loading, setLoading] = useState(false);
  const [reloadKey, setReloadKey] = useState(0);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const selected = files.find((file) => file.id === selectedId);
  const visual = useMemo(() => selected ? parseVisual(content, selected.file_type) : { editable: false, fields: [] }, [selected, content]);
  const dirty = selectedId !== null && saved !== content;

  const loadDetection = async () => {
    setLoading(true); setError(""); setNotice("");
    try {
      const found = await api.detect(uuid);
      setGameName(found.game?.game_name ?? "");
      setFiles(found.files);
      setSelectedId(found.files[0]?.id ?? null);
    } catch (reason) { setError(httpErrorToHuman(reason)); }
    finally { setLoading(false); }
  };
  useEffect(() => { void loadDetection(); }, [uuid]);
  useEffect(() => {
    if (selectedId === null) { setContent(""); setSaved(""); setRevision(""); return; }
    let active = true;
    setLoading(true); setError(""); setNotice(""); setSearch("");
    api.readFile(uuid, selectedId).then((result) => {
      if (!active) return;
      setContent(result.content); setSaved(result.content); setRevision(result.revision);
      setMode(parseVisual(result.content, result.file.file_type).editable ? "visual" : "raw");
    }).catch((reason) => { if (active) setError(httpErrorToHuman(reason)); })
      .finally(() => { if (active) setLoading(false); });
    return () => { active = false; };
  }, [uuid, selectedId, reloadKey]);

  const switchFile = (id: number) => {
    if (id === selectedId) return;
    if (dirty && !window.confirm("目前修改尚未儲存。確定放棄修改並切換檔案？")) return;
    setSelectedId(id);
  };
  const reload = () => {
    if (dirty && !window.confirm("目前修改尚未儲存。確定從伺服器重新載入？")) return;
    if (selectedId === null) { void loadDetection(); return; }
    setReloadKey((key) => key + 1);
  };
  const save = async () => {
    if (!selected || !canWrite || !dirty || saving) return;
    setSaving(true); setError(""); setNotice("");
    try {
      const result = await api.writeFile(uuid, selected.id, content, revision);
      setRevision(result.revision); setSaved(content); setNotice("設定檔已儲存。");
    } catch (reason) { setError(httpErrorToHuman(reason)); }
    finally { setSaving(false); }
  };
  const changeField = (fieldId: string, next: string | number | boolean) => {
    if (!selected) return;
    const field = visual.fields.find((item) => item.id === fieldId);
    if (!field) return;
    const changed = applyVisualEdit(content, selected.file_type, field, next);
    if (changed === null) { setError("此值無法安全寫入。請使用原始碼模式編輯。"); return; }
    setError(""); setNotice(""); setContent(changed);
  };
  const visibleFields = visual.fields.filter((field) => field.label.toLowerCase().includes(search.toLowerCase()));

  return <Stack>
    <Group justify="space-between"><div><Title order={2}>Game Config Editor</Title><Text c="dimmed">{gameName || "未偵測到遊戲"}</Text></div>
      <Button variant="light" onClick={reload} disabled={loading}>重新載入</Button></Group>
    {error && <Alert color="red">{error}</Alert>}
    {notice && <Alert color="green">{notice}</Alert>}
    {files.length === 0 && !loading && <Alert color="yellow">找不到已定義且存在的設定檔。請由管理員檢查遊戲及檔案定義。</Alert>}
    {files.length > 0 && <Grid>
      <Grid.Col span={{ base: 12, md: 3 }}><Paper withBorder p="md"><Stack gap="xs"><Title order={4}>設定檔</Title>
        {files.map((file) => <Button key={file.id} variant={file.id === selectedId ? "filled" : "subtle"}
          justify="start" fullWidth onClick={() => switchFile(file.id)} style={{ height: "auto", whiteSpace: "normal", textAlign: "left" }}>
          <span>{file.name}<Text size="xs" style={{ overflowWrap: "anywhere" }}>{file.path}</Text></span>
        </Button>)}
      </Stack></Paper></Grid.Col>
      <Grid.Col span={{ base: 12, md: 9 }}><Paper withBorder p="md" style={{ minWidth: 0 }}><Stack>
        {selected && <><div><Title order={4}>{selected.name}</Title><Text size="sm" c="dimmed" style={{ overflowWrap: "anywhere" }}>{selected.path}</Text>
          {selected.description && <Text size="sm">{selected.description}</Text>}</div>
          <Group justify="space-between">
            <SegmentedControl value={mode} onChange={(value) => setMode(value as "visual" | "raw")}
              data={[{ label: "視覺編輯", value: "visual", disabled: !visual.editable }, { label: "原始碼", value: "raw" }]} />
            <Button onClick={() => void save()} loading={saving} disabled={!canWrite || !dirty || loading}>儲存</Button>
          </Group>
          {!canWrite && <Alert color="yellow">你可以檢視設定檔，但沒有寫入權限。</Alert>}
          {!visual.editable && <Alert color="blue">{visual.reason}</Alert>}
          {mode === "visual" && visual.editable ? <>
            <TextInput placeholder="搜尋設定欄位" value={search} onChange={(event) => setSearch(event.currentTarget.value)} />
            <ScrollArea h={480}><Stack pr="sm">
              {visibleFields.length === 0 && <Text c="dimmed">找不到符合的欄位。</Text>}
              {visibleFields.map((field) => field.kind === "boolean"
                ? <Checkbox key={field.id} label={field.label} checked={Boolean(field.value)} disabled={!canWrite}
                    onChange={(event) => changeField(field.id, event.currentTarget.checked)} />
                : <TextInput key={field.id} label={field.label} value={String(field.value)} disabled={!canWrite}
                    type={field.kind === "number" ? "number" : "text"}
                    onChange={(event) => changeField(field.id, field.kind === "number" ? Number(event.currentTarget.value) : event.currentTarget.value)} />)}
            </Stack></ScrollArea>
          </> : <MonacoEditor height="480px" path={selected.path} value={content} onChange={(value) => { setContent(value ?? ""); setNotice(""); }}
            options={{ readOnly: !canWrite, minimap: { enabled: false }, wordWrap: "on" }} />}
          {dirty && <Text size="sm" c="orange">尚未儲存的修改</Text>}
        </>}
      </Stack></Paper></Grid.Col>
    </Grid>}
  </Stack>;
}

export default function ServerPage() {
  const uuid = useServerStore((state) => state.server?.uuid);
  const canWrite = useServerCan(["files.read", "files.read-content", "files.create"], false);
  return uuid ? <ServerContentContainer title="Game Config" hideTitleComponent>
    <Content key={uuid} uuid={uuid} canWrite={canWrite} />
  </ServerContentContainer> : null;
}
