package
{
   import Game.System.GameObject.Character.ZBuildTowerFire;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5354")]
   public dynamic class tower_fire_mc extends ZBuildTowerFire
   {
      
      public function tower_fire_mc()
      {
         super();
         addFrameScript(25,this.frame26,60,this.frame61,82,this.frame83);
      }
      
      internal function frame26() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame61() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame83() : *
      {
         stop();
      }
   }
}

