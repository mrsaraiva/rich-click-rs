using RichClickRs;

if (args is ["load-only"])
{
    Console.Write(typeof(RichClickConfig).Assembly.GetName().Name);
    return;
}

RichClickAbiVersion version = RichClickAbi.Validate();
using RichClickConfig config = RichClickConfig.Create();
Console.Write($"{version.AbiMajor}.{version.AbiMinor}:ready");
