using RichClickRs;

if (args.Length != 1)
{
    Console.Error.WriteLine("usage: RichClickRs.Demo <help-snapshot-hex-file>");
    return 2;
}

byte[] snapshot = Convert.FromHexString(File.ReadAllText(args[0]).Trim());
using RichClickConfig config = RichClickConfig.Create();
RichClickRenderResult rendered = RichClickRenderer.RenderHelp(snapshot, config);
Console.Write(rendered.Text);
return 0;

