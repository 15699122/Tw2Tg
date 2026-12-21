ALTER TABLE auto_tag_rules ADD COLUMN target_chat_id TEXT;
ALTER TABLE auto_tag_rules ADD COLUMN message_thread_id INTEGER
    CHECK (message_thread_id IS NULL OR message_thread_id > 0);
