unit Unit1;

interface

implementation

procedure Run;
begin
  Client.New.BaseURL('x').Accept('y').Get('/');
  RESTClient.HandleRedirects(False).Accept('z').Get('/');
  Builder.WithName(Name).Build;
end;

end.
