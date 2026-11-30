T.test("Claude accounts can be added, switched, edited and removed in Settings", async () => {
  await T.open();
  await T.click("#moreBtn");
  await T.click("#setBtn");
  const add = async (name, folder) => {
    await T.click("#claudeProfileAdd");
    await T.type(name);
    await T.click("#claudeProfileFolder");
    await T.type(folder);
    await T.click("#claudeProfileSave");
  };
  const settings = () => T.sent("saveSettings").at(-1)?.settings;
  const account = $("claudeAccount");
  T.eq(account.selectedOptions[0].text, "Default");
  await add("Work", "~/.claude-work");
  await add("Personal", "/Users/test/Claude profiles/Personal");
  T.eq(settings().claudeConfigDir, "/Users/test/Claude profiles/Personal");
  await T.click(account.picker);
  await T.shot("claude-account-picker");
  await T.click([...document.querySelectorAll(".pk-list .pk-opt")].find((o) => o.textContent === "Work"));
  T.eq(settings().claudeConfigDir, "~/.claude-work");

  await T.click("#claudeProfileEdit");
  T.eq($("claudeProfileName").value, "Work");
  T.eq($("claudeProfileFolder").value, "~/.claude-work");
  await T.shot("claude-account-edit");
  await T.click("#claudeProfileFolder");
  await T.key("ArrowLeft", ["cmd"]);
  await T.key("ArrowRight", ["cmd", "shift"]);
  await T.type("relative/path");
  await T.click("#claudeProfileSave");
  T.ok($("claudeProfileError").textContent, "a relative folder shows an error");
  T.eq(settings().claudeConfigDir, "~/.claude-work");
  await T.key("Escape");

  await T.click("#claudeProfileEdit");
  await T.click("#claudeProfileFolder");
  await T.key("ArrowLeft", ["cmd"]);
  await T.key("ArrowRight", ["cmd", "shift"]);
  await T.type("~/.claude-new-work");
  await T.click("#claudeProfileSave");
  T.eq(settings().claudeConfigDir, "~/.claude-new-work");
  await T.click("#claudeProfileEdit");
  await T.click("#claudeProfileRemove");
  await T.click("#askYes");
  T.eq(settings().claudeConfigDir, "");
  T.eq([...account.options].map((o) => o.text), ["Default", "Personal"]);
});

T.test("Claude account selection is restored from settings", async () => {
  await T.open();
  T.loadSettings({
    claudeProfiles: [{ name: "Personal", folder: "~/.claude-personal" }, { name: "Work", folder: "~/.claude-work" }],
    claudeConfigDir: "~/.claude-work"
  });
  await T.click("#moreBtn");
  await T.click("#setBtn");
  const account = $("claudeAccount");
  T.eq(account.selectedOptions[0].text, "Work");
  await T.click(account.picker);
  await T.click([...document.querySelectorAll(".pk-list .pk-opt")].find((o) => o.textContent === "Default"));
  T.eq(T.sent("saveSettings").at(-1).settings.claudeConfigDir, "");
  T.eq([...account.options].map((o) => o.text), ["Default", "Personal", "Work"]);
});
