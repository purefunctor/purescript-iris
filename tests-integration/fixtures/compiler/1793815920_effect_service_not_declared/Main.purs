module Main where

import Iris.Effect (Environment, None, getService)

newtype Console = Console Int

newtype Http = Http Int

type HttpService = Console

missing :: Environment Console -> Http
missing = getService

wrongIdentity :: Environment HttpService -> Http
wrongIdentity = getService

annotated = (getService :: Environment None -> Console)

nested environment = local environment
  where
  local :: Environment Console -> Http
  local = getService
