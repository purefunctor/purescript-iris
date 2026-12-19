module Main where

import Iris.Effect (class Has, Environment, getService)

newtype Console = Console Int

newtype Http = Http Int

console :: forall services. Has Console services => Environment services -> Console
console = getService

http :: forall services. Has Http services => Environment services -> Http
http = getService

pass :: forall value. value -> value
pass value = value

type Services = { console :: Environment Console -> Console, http :: Environment Console -> Http }

field :: Services
field = pass
  { console: console
  , http: http
  }

typed :: Services
typed = pass
  { console: console
  , http: (http :: forall services. Has Http services => Environment services -> Http)
  }

pun :: Services
pun = pass { console, http }

update :: Services
update = pass (field { http = http })
