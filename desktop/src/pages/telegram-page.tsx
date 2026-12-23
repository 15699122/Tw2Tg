import type { ReactElement } from "react";
import TelegramSettings from "../components/telegram-settings.tsx";
import { PageHeader } from "./shared.tsx";

export default function TelegramPage(): ReactElement {
  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / TELEGRAM"
        title="Telegram"
        description="配置 Telegram Bot 推送通道、投递状态、手动补推与推送确认后清理策略。"
      />
      <div className="settings-layout">
        <TelegramSettings />
      </div>
    </>
  );
}
