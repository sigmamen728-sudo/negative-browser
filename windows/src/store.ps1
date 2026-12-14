$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.IO.Compression
Add-Type -TypeDefinition @"
using System;
using System.IO;
using System.Collections.Generic;
using System.Security.Cryptography;
public static class CrxProof {
 public static string VerifiedKey;
 static int V(byte[] b,ref int p){int n=0;for(int i=0;i<5;i++){int v=b[p++];if(i==4&&v>7)throw new InvalidDataException();n|=(v&127)<<(7*i);if(v<128)return n;}throw new InvalidDataException();}
 static byte[] Part(byte[] b,ref int p,int n){if(n<0||n>b.Length-p)throw new InvalidDataException();var a=new byte[n];Buffer.BlockCopy(b,p,a,0,n);p+=n;return a;}
 static IEnumerable<byte[]> Fields(byte[] b,int wanted){int p=0;while(p<b.Length){int k=V(b,ref p);if(k%8!=2)throw new InvalidDataException();int n=V(b,ref p);var a=Part(b,ref p,n);if(k/8==wanted)yield return a;}}
 static byte[] One(byte[] b,int k){foreach(var x in Fields(b,k))return x;throw new InvalidDataException();}
 static byte[] Der(byte[] b,ref int p,int t){if(b[p++]!=t)throw new InvalidDataException();int n=b[p++];if(n>=128){int k=n-128;if(k<1||k>4)throw new InvalidDataException();n=0;while(k-->0)n=checked(n*256+b[p++]);}return Part(b,ref p,n);}
 static byte[] Num(byte[] b,ref int p){byte[] a=Der(b,ref p,2);int i=a[0]==0?1:0;return Part(a,ref i,a.Length-i);}
 static string Id(byte[] b){string s="";for(int i=0;i<16;i++){s+=(char)(97+(b[i]>>4));s+=(char)(97+(b[i]&15));}return s;}
 public static int Verify(byte[] b,string id){if(BitConverter.ToUInt32(b,0)!=0x34327243||BitConverter.ToUInt32(b,4)!=3)throw new Exception("CRX3 required");int n=BitConverter.ToInt32(b,8),p=12;if(n>1048576)throw new InvalidDataException();var h=Part(b,ref p,n);int offset=p;var sh=One(h,10000);if(Id(One(sh,1))!=id)throw new Exception("ID mismatch");foreach(var proof in Fields(h,2)){var key=One(proof,1);using(var sha=SHA256.Create()){if(Id(sha.ComputeHash(key))!=id)continue;var prefix=System.Text.Encoding.ASCII.GetBytes("CRX3 SignedData\0");sha.TransformBlock(prefix,0,prefix.Length,prefix,0);var len=BitConverter.GetBytes(sh.Length);sha.TransformBlock(len,0,4,len,0);sha.TransformBlock(sh,0,sh.Length,sh,0);sha.TransformFinalBlock(b,offset,b.Length-offset);p=0;var seq=Der(key,ref p,48);p=0;Der(seq,ref p,48);var bits=Der(seq,ref p,3);p=1;var pk=Der(bits,ref p,48);p=0;using(var rsa=new RSACryptoServiceProvider()){rsa.PersistKeyInCsp=false;rsa.ImportParameters(new RSAParameters{Modulus=Num(pk,ref p),Exponent=Num(pk,ref p)});if(rsa.VerifyHash(sha.Hash,CryptoConfig.MapNameToOID("SHA256"),One(proof,2))){VerifiedKey=Convert.ToBase64String(key);return offset;}}}}throw new Exception("Unsupported or invalid CRX signature");}
}
"@
$id=$env:NEG_STORE_ID
if($id -cnotmatch '^[a-p]{32}$'){throw 'Invalid extension ID'}
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
$r=[Net.HttpWebRequest]::Create("https://clients2.google.com/service/update2/crx?response=redirect&prodversion=145.0.0.0&acceptformat=crx3&x=id%3D$id%26installsource%3Dondemand%26uc")
$r.Timeout=30000;$r.ReadWriteTimeout=30000
$response=$r.GetResponse();$mem=New-Object IO.MemoryStream;$buf=New-Object byte[] 65536
try{$s=$response.GetResponseStream();while(($n=$s.Read($buf,0,$buf.Length)) -gt 0){if($mem.Length+$n -gt 67108864){throw 'Package exceeds 64 MiB'};$mem.Write($buf,0,$n)}}finally{$response.Dispose()}
$b=$mem.ToArray();$off=[CrxProof]::Verify($b,$id)
$zip=[IO.Compression.ZipArchive]::new([IO.MemoryStream]::new($b,$off,$b.Length-$off,$false),[IO.Compression.ZipArchiveMode]::Read)
$root=[IO.Path]::GetFullPath($env:NEG_STORE_DIR)
[IO.Directory]::CreateDirectory($root)|Out-Null
try{$total=0L;if($zip.Entries.Count -gt 15000){throw 'Too many files'}
foreach($e in $zip.Entries){$path=$e.FullName.TrimEnd('/');if(!$path){continue};foreach($part in $path.Split('/')){if(!$part -or $part -match '[\\:<>"|?*\x00-\x1f]|[. ]$|^(con|prn|aux|nul|com[1-9]|lpt[1-9])(\.|$)'){throw 'Invalid path'}}
$total+=$e.Length;if($total -gt 268435456){throw 'Package too large'};if($e.FullName.EndsWith('/') -or $path.StartsWith('_metadata/')){continue}
$dest=[IO.Path]::GetFullPath([IO.Path]::Combine($root,$path));if(!$dest.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Invalid path'}
[IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($dest))|Out-Null;$f=[IO.File]::Open($dest,[IO.FileMode]::CreateNew);$s=$e.Open();try{$w=0L;while(($n=$s.Read($buf,0,$buf.Length)) -gt 0){$w+=$n;if($w -gt $e.Length){throw 'Invalid entry size'};$f.Write($buf,0,$n)}}finally{$s.Dispose();$f.Dispose()}}
$m=[IO.File]::ReadAllText((Join-Path $root 'manifest.json'))|ConvertFrom-Json
if(!$m.name -or !$m.version){throw 'Invalid manifest'}
$m|Add-Member -NotePropertyName key -NotePropertyValue ([CrxProof]::VerifiedKey) -Force
[IO.File]::WriteAllText((Join-Path $root 'manifest.json'),($m|ConvertTo-Json -Depth 100),[Text.UTF8Encoding]::new($false))
$label=$m.name
if($label -match '^__MSG_([A-Za-z0-9_]+)__$' -and $m.default_locale -match '^[a-zA-Z0-9_@-]+$'){
    $key=$Matches[0]
    $key=$label.Substring(6,$label.Length-8)
    $locales=Join-Path $root ("_locales\"+$m.default_locale+"\messages.json")
    if(Test-Path -LiteralPath $locales){
        try{$messages=[IO.File]::ReadAllText($locales)|ConvertFrom-Json;$value=$messages.PSObject.Properties[$key].Value.message;if($value){$label=$value}}catch{}
    }
}
if($env:NEG_STORE_ICONS){
    try {
        $candidates=@()
        foreach($icons in @($m.action.default_icon,$m.browser_action.default_icon,$m.icons)){
            if($icons -is [string]){$candidates+=$icons}
            elseif($icons){$candidates+=@($icons.PSObject.Properties | Where-Object {$_.Name -match '^[0-9]{1,4}$'} | Sort-Object { [Math]::Abs([int]$_.Name-48) } | ForEach-Object {$_.Value})}
        }
        foreach($item in $candidates){
            if($item -isnot [string] -or !$item.EndsWith('.png',[StringComparison]::OrdinalIgnoreCase)){continue}
            $source=[IO.Path]::GetFullPath([IO.Path]::Combine($root,$item))
            if(!$source.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase) -or ![IO.File]::Exists($source)){continue}
            $file=[IO.FileInfo]::new($source)
            if($file.Length -lt 24 -or $file.Length -gt 24576){continue}
            [IO.Directory]::CreateDirectory($env:NEG_STORE_ICONS)|Out-Null
            [IO.File]::Copy($source,(Join-Path $env:NEG_STORE_ICONS ($id+'.png')),$true)
            break
        }
    } catch {}
}
[Console]::OutputEncoding=[Text.Encoding]::UTF8
Write-Output ("{0} {1} | {2}" -f $label,$m.version,(@($m.permissions)+@($m.host_permissions)+@($m.content_scripts|ForEach-Object {$_.matches}) -join ', '))
}finally{$zip.Dispose()}

