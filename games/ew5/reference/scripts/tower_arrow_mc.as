package
{
   import Game.System.GameObject.Character.ZBuildTowerArrow;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5411")]
   public dynamic class tower_arrow_mc extends ZBuildTowerArrow
   {
      
      public function tower_arrow_mc()
      {
         super();
         addFrameScript(25,this.frame26,44,this.frame45,66,this.frame67);
      }
      
      internal function frame26() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame45() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame67() : *
      {
         stop();
      }
   }
}

