unit Main;

interface

uses Base;

type
  TAncestor = TBaseTree;

  TStringTree = class(TAncestor)
  public
    procedure Search(const Text: string);
  end;

implementation

procedure TStringTree.Search(const Text: string);
begin
  if Ready then
    OnSearch(Self, Text);
end;

end.
