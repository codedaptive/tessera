unit Main;

interface

uses Lib;

type
  TStore = class
  public
    function GetObjectFrom(const Name: string): TObject;
  end;

procedure Run(data: TStore);

implementation

function TStore.GetObjectFrom(const Name: string): TObject; begin Result := nil; end;

procedure Run(data: TStore);
var
  P: Pointer;
begin
  P := system.TypeInfo(TStore);
  data.GetObjectFrom('setting');
end;

end.
