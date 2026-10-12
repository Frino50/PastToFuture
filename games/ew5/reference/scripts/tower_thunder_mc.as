package
{
   import Game.System.GameObject.Character.ZBuildTowerThunder;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5450")]
   public dynamic class tower_thunder_mc extends ZBuildTowerThunder
   {
      
      public function tower_thunder_mc()
      {
         super();
         addFrameScript(25,this.frame26,61,this.frame62,83,this.frame84);
      }
      
      internal function frame26() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame62() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame84() : *
      {
         stop();
      }
   }
}

