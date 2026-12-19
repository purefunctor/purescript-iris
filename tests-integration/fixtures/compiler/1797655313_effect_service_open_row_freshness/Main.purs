module Main where

import Iris.Effect (class Has, getService)
import Record as Record
import Type.Proxy (Proxy(..))

newtype Console = Console Int

newtype Http = Http Int

unguarded :: forall input. Has Http input => Record (console :: Console | input) -> Http
unguarded = getService

http :: forall services. Has Http services => Record services -> Http
http = getService

segment environment = http (Record.insert (Proxy :: Proxy "console") (Console 1) environment)

repeated :: Http
repeated = segment { console: Console 2, http: Http 3 }
