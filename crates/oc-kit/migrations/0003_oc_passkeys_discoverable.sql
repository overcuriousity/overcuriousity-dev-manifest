-- 1: registered as a discoverable credential (2026.12.2 on). NULL: registered earlier, when
-- security keys could make one that usernameless sign-in cannot use.
ALTER TABLE oc_passkeys ADD COLUMN discoverable INTEGER;
