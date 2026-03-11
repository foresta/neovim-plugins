vim.api.nvim_create_user_command("Hello", function()
  require("hello").greet()
end, { desc = "Greet with hello.nvim" })
