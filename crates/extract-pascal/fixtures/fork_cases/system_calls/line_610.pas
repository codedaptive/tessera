unit Lib;

interface

type
  TClient = class
    Items: record
      Name: string;
      procedure Clear;
    end;
    procedure Insert(Index: Integer; const S: string);
  end;

procedure Log(const S: string);

implementation

procedure TClient.Insert(Index: Integer; const S: string); begin end;

procedure Log(const S: string);
begin
end;

begin
end.
