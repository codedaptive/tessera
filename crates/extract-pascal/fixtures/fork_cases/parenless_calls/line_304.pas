unit Main;

interface

uses Other, Lib;

type
  TChild = class(TBase)
  public
    procedure Run;
  end;

implementation

procedure TChild.Run;
begin
  Setup;
  Helper;
  Teardown;
end;

end.
