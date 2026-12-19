module Main where

import Iris.Effect (class Has, Environment, getService, type (&))
import Iris.Effect.Environment ((&))
import Iris.Effect.Environment as Environment

newtype Console = Console Int

newtype Http = Http Int

unguarded :: forall input. Has Http input => Environment (Console & input) -> Http
unguarded = getService

http :: forall services. Has Http services => Environment services -> Http
http = getService

segment environment = http (Environment.insert (Console 1) environment)

repeated :: Http
repeated = segment (Console 2 & Http 3)

visible :: forall input. Has Http input => Environment (Console & input) -> Http
visible environment = http (Environment.insert (Console 4) environment)
