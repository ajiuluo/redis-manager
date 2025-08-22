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
        >
          <template #header>
            <span class="header-text">{{ connectionTitle(connection) }}</span>
          </template>
          <template #header-extra>
            <div class="action-icons">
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
              v-model:value="selectedKey"
              :options="optionsRef"
              style="width: 100px"
            ></n-select>
            <n-button>新增key</n-button>
          </div>

          <n-list v-if="hasKeys(connection.id)" class="key-list">
            <n-list-item
              v-for="key in getKeys(connection.id)"
              :key="key"
              @click.stop="onSelectKey(connection.id as number, key)"
              class="key-item"
            >
              {{ key }}
            </n-list-item>
          </n-list>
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
import { onMounted, reactive, ref } from "vue";
import { Connection } from "../types/connection";
import { Delete16Regular, DocumentEdit20Regular } from "@vicons/fluent";
import { useDialog, useMessage, LoadingBarProviderInst } from "naive-ui";
import ConnectionForm from "../components/ConnectionForm.vue";
import redisApi from "../api/redis";

interface Emits {
  (e: "delete", id: number | undefined): void;
  (e: "update", connection: Connection): void;
  (e: "on-select-key", data: { id: number; key: string }): void;
}

defineProps<{
  connections: Connection[];
}>();
const emit = defineEmits<Emits>();

const message = useMessage();
const dialog = useDialog();

const currentConnection = reactive<Partial<Connection>>({});
const showEditModal = ref(false);
const connectionKeysMap = reactive<Record<number, string[] | undefined>>({});
const loadingBar = ref<LoadingBarProviderInst | null>(null);
const selectedKey = ref<string | null>(null);

const optionsRef = ref([
  { label: "DB1", value: "1" },
  { label: "DB2", value: "2" },
  { label: "DB3", value: "3" },
  { label: "DB4", value: "4" },
  { label: "DB5", value: "5" },
  { label: "DB6", value: "6" },
  { label: "DB7", value: "7" },
  { label: "DB8", value: "8" },
  { label: "DB9", value: "9" },
  { label: "DB10", value: "10" },
  { label: "DB11", value: "11" },
  { label: "DB12", value: "12" },
  { label: "DB13", value: "13" },
  { label: "DB14", value: "14" },
  { label: "DB15", value: "15" },
]);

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
    return;
  }
  if (loadingBar.value) loadingBar.value.start(); // 开始顶部加载条

  try {
    const keys = await redisApi.listKeys(connection.id);
    connectionKeysMap[connection.id] = keys;
  } catch (error) {
    console.error("获取键列表失败:", error);
    message.error("获取键列表失败");
  } finally {
    if (loadingBar.value) loadingBar.value.finish(); // 完成顶部加载条
  }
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

const onSelectKey = (id: number, key: string) => {
  emit("on-select-key", { id, key });
};
onMounted(() => {
  if (optionsRef.value.length > 0) {
    selectedKey.value = optionsRef.value[0].value;
  }
});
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
  padding: 0 12px;
  display: flex;
  align-items: center;
}

/* hover 效果放到 header 上 */
.connection-item :deep(.n-collapse-item__header:hover) {
  background-color: var(--item-hover-bg);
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
  width: 100%;
  gap: 12px;
  /* margin: 0;
		bottom: 0;
		padding: 8px; */
  margin-bottom: 0;
  background-color: #2b2b2b !important; /* 覆盖父容器背景 */
  position: sticky;
  z-index: 2; /* 提高层级，避免被 collapse 的背景挡住 */
}

.key-list {
  max-height: 500px;
  overflow-y: auto;
  margin-top: 8px;
  font-size: 12px;
}

.key-item:hover {
  background-color: #343e43;
  color: #fff;
}
</style>
