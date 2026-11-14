unit Main;

interface

uses Lib;

procedure Run(var S: string);

implementation

procedure Run(var S: string);
begin
  Insert('x', S, 1);
  Log(S);
end;

end.
