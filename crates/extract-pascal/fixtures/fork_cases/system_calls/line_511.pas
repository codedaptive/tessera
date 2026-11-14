unit Main;

interface

uses Lib;

procedure Run(const Name: string);

implementation

procedure Run(const Name: string);
begin
  if FileSize(Name) > 0 then
    crc32c(0, nil, 0);
end;

end.
