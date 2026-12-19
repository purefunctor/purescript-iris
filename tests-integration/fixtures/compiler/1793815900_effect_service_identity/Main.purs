module Main where

import Iris.Effect (Environment, getService, type (&))
import Iris.Effect.Environment ((&))
import Iris.Effect.Environment as Environment
import Services (Console(..), Http(..))

console :: Environment (Console & Http) -> Console
console = getService

http :: Environment (Console & Http) -> Http
http = getService

reordered :: Environment (Http & Console) -> Console
reordered = getService

type ConsoleAlias = Console

aliased :: Environment ConsoleAlias -> Console
aliased = getService

consoleValue :: Console
consoleValue = console (Console 19 & Http 23)

httpValue :: Http
httpValue = http (Console 19 & Http 23)

reorderedValue :: Console
reorderedValue = reordered (Console 42 & Http 9)

aliasedValue :: Console
aliasedValue = aliased (Environment.singleton (Console 51))
