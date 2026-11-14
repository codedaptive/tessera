unit Lib;

interface

type
  TRec = record
    length: Integer;
    high: Integer;
  end;

  TOther = class
  private
    FObj: TObject;
  public
    function TypeInfo: Pointer;
    procedure Move(A, B: Integer);
    function SizeOf: Integer;
    property Pointer: TObject read FObj;
  end;

var
  dec: Integer;

implementation

function TOther.TypeInfo: Pointer; begin Result := nil; end;
procedure TOther.Move(A, B: Integer); begin end;
function TOther.SizeOf: Integer; begin Result := 0; end;

end.
