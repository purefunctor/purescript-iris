module Main where

import Iris.Effect (class Has, getService)
import Prim.Row (class Lacks)
import Record as Record
import Type.Proxy (Proxy(..))

newtype Console = Console Int

newtype Http = Http Int

visible :: forall tail. Record (console :: Console | tail) -> Console
visible = getService

delegated :: forall input. Has Http input => Lacks "console" input => Record (console :: Console | input) -> Http
delegated = getService

http :: forall services. Has Http services => Record services -> Http
http = getService

segment environment = http (Record.insert (Proxy :: Proxy "console") (Console 1) environment)

closed :: Http
closed = segment { http: Http 2 }

fromTail :: Http
fromTail = delegated { console: Console 3, http: Http 4 }

fromVisible :: Console
fromVisible = visible { console: Console 5, http: Http 6 }
