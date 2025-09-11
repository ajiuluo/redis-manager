<template>
  <n-loading-bar-provider ref="loadingBar">
    <div class="connection-container">
      <n-collapse 
        :accordion="true" 
        v-model:expanded-names="expandedNames"
        class="connection-collapse"
        @update:expanded-names="handleExpandedChange"
      >
        <n-collapse-item
          v-for="connection in connections"
          :key="connection.id"
          :name="connection.id"
          class="connection-item"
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
              >{{ $t('redis.addKey') }}</n-button
            >
          </div>
          <div class="select-container">
            <n-input :placeholder="$t('redis.searchKeys')" v-model:value="pattern">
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
        :title="$t('connection.editConnection')"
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
import { reactive, ref, h, nextTick } from "vue";
import { useI18n } from "vue-i18n";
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

interface Props {
  connections: Connection[];
}

const props = defineProps<Props>();
const emit = defineEmits<Emits>();

const { t } = useI18n();
const message = useMessage();
const dialog = useDialog();

const currentConnection = reactive<Partial<Connection>>({});
const showEditModal = ref(false);
const connectionKeysMap = reactive<Record<number, TreeOption[] | undefined>>(
  {}
);
const loadingBar = ref<LoadingBarProviderInst | null>(null);
const selectedKeyMap = reactive<Record<number, number | null>>({});
// 使用 n-collapse 的 expandedNames 模式替代自定义 expandedMap
const expandedNames = ref<(string | number)[]>([]);
const pattern = ref("");

const dbOptions = ref<any[]>([]);

const connectionTitle = (conn: Connection) =>
  conn.connectionName || `${conn.host}:${conn.port}`;

const hasKeys = (id?: number) => id && connectionKeysMap[id] !== undefined;
const getKeys = (id?: number) => (id ? connectionKeysMap[id] || [] : []);

// 处理手风琴面板展开状态变化
const handleExpandedChange = async (names: (string | number)[]) => {
  expandedNames.value = names;
  
  // 如果有新展开的面板，加载其数据
  if (names.length > 0) {
    const connectionId = names[0] as number;
    const connection = props.connections.find(c => c.id === connectionId);
    if (connection && !hasKeys(connectionId)) {
      await loadConnectionData(connection);
    }
  }
};

// 加载连接数据
const loadConnectionData = async (connection: Connection) => {
  if (!connection.id) {
    message.error(t('errors.connectionFailed'));
    return;
  }

  if (loadingBar.value) loadingBar.value.start(); // 开始顶部加载条

  try {
    await initializeDbOptions(connection.id);
    const selectedKey = selectedKeyMap[connection.id!]
      ? selectedKeyMap[connection.id!]
      : 0;
    const keys = await redisApi.keysTree(connection.id, selectedKey as number);
    connectionKeysMap[connection.id] = keys as any;
  } catch (error) {
    console.error("Failed to get key list:", error);
    message.error(t('errors.loadError'));
  } finally {
    if (loadingBar.value) loadingBar.value.finish(); // 完成顶部加载条
  }
};

const initializeDbOptions = async (id: number) => {
  try {
    const info: any = await redisApi.getServerInfo(id);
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
    console.error("Failed to get database options:", error);
    message.error(t('errors.loadError'));
  }
};

const handleUpdateSelectedValue = async (connection: Connection) => {
  connectionKeysMap[connection.id!] = undefined;
  await loadConnectionData(connection);
};

const handleFlushConnection = async (connection: Connection) => {
  await handleUpdateSelectedValue(connection);
};


const handleEditConnection = (connection: Connection) => {
  const isExpanded = expandedNames.value.includes(connection.id!);
  
  if (isExpanded) {
    dialog.warning({
      title: t('connection.confirmClose'),
      content: t('connection.confirmCloseMessage', { connection: connectionTitle(connection) }),
      positiveText: t('common.confirm'),
      negativeText: t('common.cancel'),
      async onPositiveClick() {
        expandedNames.value = []; // 关闭所有展开的面板
        await nextTick(); // 等待折叠面板收起

        Object.assign(currentConnection, { ...connection });
        showEditModal.value = true;
      },
      onNegativeClick() {
        message.info(t('common.cancelOperation'));
      },
    });
  } else {
    Object.assign(currentConnection, { ...connection });
    showEditModal.value = true;
  }
};

const handleUpdateSubmit = (connection: Connection) => {
  emit("update", connection);
  showEditModal.value = false;
};

const handleDeleteConnection = (connection: Connection) => {
  dialog.warning({
    title: t('connection.confirmDelete'),
    content: t('connection.confirmDeleteMessage', { connection: connectionTitle(connection) }),
    positiveText: t('common.confirm'),
    negativeText: t('common.cancel'),
    async onPositiveClick() {
      emit("delete", connection.id);
    },
    onNegativeClick() {
      message.info(t('common.cancelOperation'));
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
    default: () =>
      h(expanded ? FolderOpen16Regular : Folder48Regular, {
        style: { color: "#409eff" },
      }),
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
  width: 100%;
  font-size: 16px;
}

/* 只给 header 上背景色 */
.connection-item :deep(.n-collapse-item__header) {
  background-color: var(--item-bg);
  border-radius: 6px;
  padding-left: 6px;
  display: flex;
  align-items: center;
  min-height: 46px;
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
