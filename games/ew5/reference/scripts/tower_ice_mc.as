package
{
   import Game.System.GameObject.Character.ZBuildTowerIce;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5387")]
   public dynamic class tower_ice_mc extends ZBuildTowerIce
   {
      
      public function tower_ice_mc()
      {
         super();
         addFrameScript(25,this.frame26,49,this.frame50,71,this.frame72);
      }
      
      internal function frame26() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame50() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame72() : *
      {
         stop();
      }
   }
}

