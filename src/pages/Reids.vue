<template>
  <n-layout class="full-layout">
    <n-layout-header>
      <n-space size="small" class="header-actions">
        <n-button
          v-for="btn in headerButtons"
          :key="btn.label"
          :type="btn.type"
          @click="btn.onClick"
        >
          <n-icon size="20px">
            <component :is="btn.icon" />
          </n-icon>
          {{ btn.label }}
        </n-button>
      </n-space>
    </n-layout-header>

    <n-layout has-sider class="has-sider-layout">
      <n-split
        direction="horizontal"
        :default-size="0.3"
        :max="0.75"
        :min="0.25"
      >
        <template #1>
          <n-layout-sider
            ref="siderRef"
            content-style="padding: 5px;"
            :width="'100%'"
            collapse-mode="width"
          >
            <ConnectionList
              :connections="connections"
              @delete="handleDelete"
              @update="handleUpdate"
              @on-select-key="handleSelectKey"
            />
          </n-layout-sider>
        </template>
        <template #2>
          <n-layout-content>
            <n-card class="editor-card" v-show="selectKeyValue">
              <div class="editor-header">
                <n-input
                  class="input"
                  readonly
                  type="text"
                  style="--n-padding-left: 0"
                  v-model:value="selectKey"
                >
                  <template #prefix>
                    <n-tag
                      :bordered="false"
                      style="
                        margin-right: 8px;
                        height: 100%;
                        background-color: #487ce7;
                      "
                    >
                      KEY
                    </n-tag>
                  </template>
                </n-input>
                <n-input
                  class="input"
                  readonly
                  type="text"
                  style="--n-padding-left: 0"
                  v-model:value="ttlValue"
                >
                  <template #prefix>
                    <n-tag
                      :bordered="false"
                      style="
                        margin-right: 8px;
                        height: 100%;
                        background-color: #487ce7;
                      "
                    >
                      TTL
                    </n-tag>
                  </template>
                </n-input>
              </div>
              <div class="editor-container">
                <VueMonacoEditor
                  v-model:value="formattedJson"
                  language="json"
                  theme="vs-dark"
                  :options="{
                    automaticLayout: true,
                    minimap: { enabled: false },
                    scrollBeyondLastLine: false,
                    wordWrap: 'on',
                    validate: true,
                  }"
                />
              </div>
              <div class="editor-footer">
                <n-button type="primary" size="small"> 保存 </n-button>
              </div>
            </n-card>
          </n-layout-content>
        </template>
      </n-split>
    </n-layout>

    <n-modal
      v-model:show="centerDialogVisible"
      title="新建连接"
      preset="card"
      style="width: 500px"
    >
      <ConnectionForm @submit="handleCreateSubmit" />
    </n-modal>
  </n-layout>
</template>

<script lang="ts" setup>
import {
  Add20Regular,
  Settings16Regular,
  ContentView20Regular,
} from "@vicons/fluent";
import { ref, reactive, onMounted, computed } from "vue";
import { useMessage, type LayoutSiderInst } from "naive-ui";
import type { Connection } from "../types/connection";
import ConnectionForm from "../components/ConnectionForm.vue";
import ConnectionList from "../components/ConnectionList.vue";
import connectionApi from "../api/connection";
import redisApi from "../api/redis";
import VueMonacoEditor from "monaco-editor-vue3";

const centerDialogVisible = ref(false);
const connections = reactive<Connection[]>([]);
const siderRef = ref<LayoutSiderInst | null>(null);
const selectKeyValue = ref("");
const selectKey = ref(" ");
const ttlValue = ref("-1");

const message = useMessage();

const handleSelectKey = async (data: { id: number; key: string }) => {
  try {
    const value = await redisApi.getValue(data.id, data.key);
    selectKey.value = data.key;
    selectKeyValue.value = value;
  } catch (err) {
    message.error("获取值失败");
    console.error("获取值失败:", err);
  }
};

const handleCreateSubmit = async (form: Connection) => {
  try {
    await connectionApi.createConnection(form);
    centerDialogVisible.value = false;
    await refreshConnections();
  } catch (err) {
    console.error("创建连接失败:", err);
  }
};

const handleDelete = async (id?: number) => {
  if (!id) return;
  try {
    await connectionApi.deleteConnection(id);
    await refreshConnections();
  } catch (err) {
    message.success("删除失败");
    console.error("删除连接失败:", err);
  }
  message.success("删除成功");
};

const handleUpdate = async (form: Connection) => {
  try {
    await connectionApi.updateConnection(form);
    await refreshConnections();
  } catch (err) {
    message.success("更新失败");
    console.error("更新连接失败:", err);
  }
  message.success("修改成功");
};

const refreshConnections = async () => {
  try {
    const result = await connectionApi.getConnections();
    connections.splice(0, connections.length, ...result);
  } catch (err) {
    console.error("获取连接失败:", err);
  }
};

const headerButtons = [
  {
    label: "新建连接",
    icon: Add20Regular,
    type: "info",
    onClick: () => (centerDialogVisible.value = true),
  },
  {
    label: "",
    icon: Settings16Regular,
    type: "primary",
    onClick: () => console.log("设置"),
  },
  {
    label: "",
    icon: ContentView20Regular,
    type: "primary",
    onClick: () => console.log("查看内容"),
  },
];
const formattedJson = computed(() => {
  try {
    // 如果 selectKeyValue 是字符串，先转成对象
    const obj =
      typeof selectKeyValue.value === "string"
        ? JSON.parse(selectKeyValue.value)
        : selectKeyValue.value;
    // 格式化缩进 2 格
    return JSON.stringify(obj, null, 2);
  } catch (err) {
    // 如果不是 JSON，就直接返回原字符串
    return selectKeyValue.value;
  }
});

onMounted(refreshConnections);
</script>

<style scoped>
.full-layout {
  height: 100%;
  width: 100%;
  background-color: #121212;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.n-layout-header {
  box-shadow: 0 2px 8px rgba(82, 81, 81, 0.2);
  z-index: 10;
  height: 8vh;
}
.has-sider-layout {
  height: 92vh;
}
.header-actions {
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100%;
  padding-left: 10px;
}
.n-layout-sider {
  box-shadow: 2px 0 8px rgba(255, 255, 255, 0.1);
  color: #ccc;
}
.n-layout-content {
  margin: 10px 0 0 10px;
  border-radius: 8px;
  box-shadow: 2px 0 8px rgba(255, 255, 255, 0.1);
  overflow: auto;
  height: 100%;
}
.n-button {
  color: #f5f2f2;
  transition: color 0.3s ease;
}
.editor-card {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.editor-header {
  flex: 0 0 auto; /* 固定高度 */
  display: flex;
  gap: 12px;
  align-items: center;
}

.editor-container {
  margin-top: 10px;
  height: 600px; /* ⭐ 关键：防止子元素溢出 */
  border: 1px solid #ccc;
}

.editor-container > * {
  width: 100%;
  height: 100%; /* 让 Monaco 撑满容器 */
}
.editor-footer {
  margin-top: 10px;
  flex: 0 0 auto; /* 固定高度 */
  display: flex;
  align-items: center;
}

.input {
  border-radius: 4px;
  border: 1px solid #ccc;
}
</style>
