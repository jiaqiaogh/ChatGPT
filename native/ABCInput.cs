using System;
using System.Drawing;
using System.Text;
using System.Windows.Forms;
static class ABCInput {
 [STAThread] static int Main() {
  if (IntPtr.Size != 4) return 2;
  using (var form = new Form { Text = "智能ABC · x86", Width = 650, Height = 240, StartPosition = FormStartPosition.CenterScreen, TopMost = true, Font = new Font("Microsoft YaHei", 11) })
  using (var input = new TextBox { Multiline = true, Dock = DockStyle.Fill, ScrollBars = ScrollBars.Vertical, ImeMode = ImeMode.On, AcceptsReturn = true })
  using (var button = new Button { Text = "填入 ChatGPT（不自动发送）", Dock = DockStyle.Bottom, Height = 42 }) {
   button.Click += (s,e) => { if (input.Text.Length == 0) return; try { Clipboard.SetText(input.Text); } catch { } form.DialogResult = DialogResult.OK; form.Close(); };
   form.Controls.Add(input); form.Controls.Add(button); form.Shown += (s,e) => input.Focus();
   if (form.ShowDialog() != DialogResult.OK) return 1;
   Console.OutputEncoding = new UTF8Encoding(false); Console.Write(input.Text); return 0;
  }
 }
}
