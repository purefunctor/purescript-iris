module Main where

import Iris.Effect (class Has, Environment, getService, type (&))
import Iris.Effect.Environment ((&))
import Iris.Effect.Environment as Environment

newtype Console = Console Int

newtype Http = Http Int

visible :: forall tail. Environment (Console & tail) -> Console
visible = getService

delegated :: forall input. Has Http input => Environment (Console & input) -> Http
delegated = getService

http :: forall services. Has Http services => Environment services -> Http
http = getService

segment environment = http (Environment.insert (Console 1) environment)

closed :: Http
closed = segment (Environment.singleton (Http 2))

fromTail :: Http
fromTail = delegated (Console 3 & Http 4)

fromVisible :: Console
fromVisible = visible (Console 5 & Http 6)
