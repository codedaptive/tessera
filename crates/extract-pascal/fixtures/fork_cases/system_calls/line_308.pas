unit Lib;

interface

type
  THandleAlloc = function(Parent: Pointer; var Handle: Pointer): Integer;
  THasher = function(Crc: Cardinal; Buf: Pointer; Len: Cardinal): Cardinal;

  TOciLib = class
  public
    HandleAlloc: THandleAlloc;
  end;

  TDynHasher = class
  private
    FHasher: THasher;
  public
    property Hasher: THasher read FHasher;
    property Direct: THasher read FHasher;
  end;

implementation

end.
