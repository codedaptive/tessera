unit Lib;

interface

type
  THasher = function(Crc: Cardinal; Buf: Pointer; Len: Cardinal): Cardinal;

var
  crc32c: THasher;

function FileSize(const FileName: string): Int64;

implementation

function FileSize(const FileName: string): Int64;
begin
  Result := 0;
end;

begin
  crc32c := nil;
end.
