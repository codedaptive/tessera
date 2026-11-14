unit Hash;

interface

type
  THasher = function(Crc: Cardinal; Buf: Pointer; Len: Cardinal): Cardinal;

var
  DefaultHasher: THasher;

implementation

end.
