<template>
  <n-loading-bar-provider ref="loadingBar">
    <div class="connection-container">
      <n-collapse :accordion="true">
        <n-collapse-item
          v-for="connection in connections"
          :key="connection.id"
          class="connection-item"
          size="small"
          @click="toggleConnectionKeys(connection)"
          v-model:expanded="expandedMap[connection.id!]"
        >
          <template #arrow>
            <n-icon> </n-icon>
          </template>
          <template #header>
            <span class="header-text">{{ connectionTitle(connection) }}</span>
          </template>
          <template #header-extra>
            <div class="action-icons">
              <n-icon
                size="20"
                class="icon flush-icon"
                @click.stop="handleFlushConnection(connection)"
              >
                <ArrowClockwise16Regular />
              </n-icon>
              <n-icon
                size="20"
                class="icon edit-icon"
                @click.stop="handleEditConnection(connection)"
              >
                <DocumentEdit20Regular />
              </n-icon>
              <n-icon
                size="20"
                class="icon delete-icon"
                @click.stop="handleDeleteConnection(connection)"
              >
                <Delete16Regular />
              </n-icon>
            </div>
          </template>
          <div class="key-container">
            <n-select
              v-model:value="selectedKeyMap[connection.id!]"
              :options="dbOptions"
              @update:value="handleUpdateSelectedValue(connection)"
              style="width: 150px"
            ></n-select>
            <n-button type="info" style="width: 150px; color: #fff"
              >新增键值</n-button
            >
          </div>
          <div class="select-container">
            <n-input placeholder="请输入" v-model:value="pattern">
              <template #suffix>
                <n-icon>
                  <Search16Regular />
                </n-icon>
              </template>
            </n-input>
          </div>

          <n-tree
            class="key-list"
            expand-on-click
            block-line
            :show-irrelevant-nodes="false"
            :pattern="pattern"
            :show-line="true"
            :indent="20"
            v-if="hasKeys(connection.id)"
            :data="getKeys(connection.id)"
            :render-switcher-icon="renderSwitcherIconWithExpanded"
            selectable
            :node-props="nodeProps(connection.id!)"
          />
        </n-collapse-item>
      </n-collapse>

      <n-modal
        v-model:show="showEditModal"
        title="修改连接"
        preset="card"
        style="width: 500px"
      >
        <ConnectionForm
          @submit="handleUpdateSubmit"
          :conn="currentConnection"
        />
      </n-modal>
    </div>
  </n-loading-bar-provider>
</template>

<script setup lang="ts">
import { reactive, ref, h } from "vue";
import { Connection } from "../types/connection";
import {
  Delete16Regular,
  DocumentEdit20Regular,
  FolderOpen16Regular,
  Folder48Regular,
  Search16Regular,
  ArrowClockwise16Regular,
} from "@vicons/fluent";
import { useDialog, useMessage, LoadingBarProviderInst } from "naive-ui";
import type { TreeOption } from "naive-ui";
import { NIcon } from "naive-ui";
import ConnectionForm from "../components/ConnectionForm.vue";
import redisApi from "../api/redis";

interface Emits {
  (e: "delete", id: number | undefined): void;
  (e: "update", connection: Connection): void;
  (e: "on-select-key", data: { id: number; db: number; key: string }): void;
}

defineProps<{
  connections: Connection[];
}>();
const emit = defineEmits<Emits>();

const message = useMessage();
const dialog = useDialog();

const currentConnection = reactive<Partial<Connection>>({});
const showEditModal = ref(false);
const connectionKeysMap = reactive<Record<number, TreeOption[] | undefined>>(
  {}
);
const loadingBar = ref<LoadingBarProviderInst | null>(null);
const selectedKeyMap = reactive<Record<number, number | null>>({});
const expandedMap = reactive<Record<number, boolean>>({});
const pattern = ref("");

const dbOptions = ref<any[]>([]);

const connectionTitle = (conn: Connection) =>
  conn.connectionName || `${conn.host}:${conn.port}`;

const hasKeys = (id?: number) => id && connectionKeysMap[id] !== undefined;
const getKeys = (id?: number) => (id ? connectionKeysMap[id] || [] : []);

const toggleConnectionKeys = async (connection: Connection) => {
  if (!connection.id) {
    message.error("连接信息不存在");
    return;
  }
  if (hasKeys(connection.id)) {
    expandedMap[connection.id!] = !expandedMap[connection.id!];
    return;
  }
  if (loadingBar.value) loadingBar.value.start(); // 开始顶部加载条

  try {
    await initializeDbOptions(connection.id);
    const selectedKey = selectedKeyMap[connection.id!]
      ? selectedKeyMap[connection.id!]
      : 0;
    const keys = await redisApi.listKeys(connection.id, selectedKey as number);
    connectionKeysMap[connection.id] = buildTree(keys);
    expandedMap[connection.id!] = true;
  } catch (error) {
    console.error("获取键列表失败:", error);
    message.error("获取键列表失败");
  } finally {
    if (loadingBar.value) loadingBar.value.finish(); // 完成顶部加载条
  }
};

const initializeDbOptions = async (id: number) => {
  try {
    const info: any = await redisApi.info(id);
    dbOptions.value = Object.entries(info.keyspace)
      .map(([k, v]) => ({
        label: `${k} (${(v as any).keys})`,
        value: parseInt(k.slice(2)),
      }))
      .sort((a, b) => a.value - b.value);

    if (dbOptions.value.length > 0 && selectedKeyMap[id] === undefined) {
      selectedKeyMap[id] = dbOptions.value[0].value;
    }
  } catch (error) {
    console.error("获取数据库选项失败:", error);
    message.error("获取数据库选项失败");
  }
};

const handleUpdateSelectedValue = async (connection: Connection) => {
  console.log("更新选中值", selectedKeyMap[connection.id!]);
  connectionKeysMap[connection.id!] = undefined;
  await toggleConnectionKeys(connection);
};

const handleFlushConnection = async (connection: Connection) => {
  await handleUpdateSelectedValue(connection);
};

const buildTree = (paths: string[]): TreeOption[] => {
  const root: Record<string, TreeOption> = {};
  for (const path of paths) {
    const parts = path.split(":");
    let currentLevel = root;
    let fullKey = "";
    for (let i = 0; i < parts.length; i++) {
      const part = parts[i];
      fullKey = fullKey ? `${fullKey}:${part}` : part;
      if (!currentLevel[part]) {
        currentLevel[part] = {
          label: part,
          key: fullKey,
          children: {},
        } as any;
      }
      if (i < parts.length - 1) {
        currentLevel = (currentLevel[part].children as any) || {};
        currentLevel[part] = currentLevel[part] || {};
      }
    }
  }

  // 递归把 children 从对象转数组
  const convert = (nodeMap: Record<string, TreeOption>): TreeOption[] => {
    return Object.values(nodeMap).map((node) => ({
      label: node.label,
      key: node.key,
      children:
        node.children && Object.keys(node.children).length > 0
          ? convert(node.children as any)
          : undefined,
    }));
  };

  return convert(root);
};

const handleEditConnection = (connection: Connection) => {
  Object.assign(currentConnection, { ...connection });
  showEditModal.value = true;
};

const handleUpdateSubmit = (connection: Connection) => {
  emit("update", connection);
  showEditModal.value = false;
};

const handleDeleteConnection = (connection: Connection) => {
  dialog.warning({
    title: "确认删除",
    content: `确认删除连接 ${connectionTitle(connection)} 吗？`,
    positiveText: "确认",
    negativeText: "取消",
    async onPositiveClick() {
      emit("delete", connection.id);
    },
    onNegativeClick() {
      message.info("已取消删除操作");
    },
  });
};

const nodeProps =
  (id: number) =>
  ({ option }: any) => {
    return {
      onClick: () => {
        if (option.children) {
          return;
        }
        const key: string = option.key;
        emit("on-select-key", { id, db: selectedKeyMap[id]!, key });
      },
    };
  };

const renderSwitcherIconWithExpanded = ({ expanded }: { expanded: boolean }) =>
  h(NIcon, null, {
    default: () => h(expanded ? FolderOpen16Regular : Folder48Regular),
  });

// onMounted(() => {
//   if (dbOptions.value.length > 0) {
//     selectedKey.value = dbOptions.value[0].value;
//   }
// });
</script>

<style scoped>
.connection-container {
  --icon-color: #ccc;
  --icon-hover-color: #2d274b;
  --item-bg: #1e1e1e;
  --item-hover-bg: #487ce7;
  user-select: none;
  -webkit-user-select: none;
  width: 100%;
}

.connection-item {
  background-color: transparent; /* 折叠内容透明 */
  border-radius: 6px;
  cursor: pointer;
  transition: background-color 0.3s ease, box-shadow 0.3s ease;
  user-select: none;
  margin-top: 8px;
  width: 100%;
  font-size: 16px;
}

/* 只给 header 上背景色 */
.connection-item :deep(.n-collapse-item__header) {
  background-color: var(--item-bg);
  border-radius: 6px;
  min-height: 48px;
  padding-left: 6px;
  display: flex;
  align-items: center;
}

/* hover 效果放到 header 上 */
.connection-item :deep(.n-collapse-item__header:hover) {
  background-color: var(--item-hover-bg);
}

.connection-item :deep(.n-collapse-item-arrow) {
  width: 0;
}

.connection-item .header-text {
  display: inline-block;
  width: 150px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  vertical-align: middle;
}

.action-icons {
  display: flex;
  gap: 12px;
  align-items: center;
}

.icon {
  cursor: pointer;
  color: var(--icon-color);
  transition: color 0.3s ease;
}

.icon:hover {
  color: var(--icon-hover-color);
}

.edit-icon:hover {
  color: #409eff;
}

.delete-icon:hover {
  color: #f56c6c;
}

.key-container {
  display: flex;
  justify-content: space-between;
  width: 100%;
  margin-bottom: 0;
  position: sticky;
  z-index: 2; /* 提高层级，避免被 collapse 的背景挡住 */
}

.select-container {
  display: flex;
  width: 100%;
  margin-top: 10px;
  background-color: #2b2b2b !important; /* 覆盖父容器背景 */
  position: sticky;
  z-index: 2; /* 提高层级，避免被 collapse 的背景挡住 */
}

.key-list {
  height: 400px;
  overflow-y: auto;
  /*margin-top: 8px;*/
  font-size: 14px;
}
/* 禁用折叠图标旋转 */
.key-list :deep(.n-tree-node-switcher--expanded) {
  transition: none !important;
  transform: none !important;
}
</style>
