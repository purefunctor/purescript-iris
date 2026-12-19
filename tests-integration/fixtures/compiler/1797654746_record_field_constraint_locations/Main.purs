module Main where

import Iris.Effect (class Has, getService)

newtype Console = Console Int

newtype Http = Http Int

console :: forall services. Has Console services => Record services -> Console
console = getService

http :: forall services. Has Http services => Record services -> Http
http = getService

pass :: forall value. value -> value
pass value = value

type Services = { console :: Record (console :: Console) -> Console, http :: Record (console :: Console) -> Http }

field :: Services
field = pass
  { console: console
  , http: http
  }

typed :: Services
typed = pass
  { console: console
  , http: (http :: forall services. Has Http services => Record services -> Http)
  }

pun :: Services
pun = pass { console, http }

update :: Services
update = pass (field { http = http })
