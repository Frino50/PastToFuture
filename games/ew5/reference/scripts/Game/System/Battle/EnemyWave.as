package Game.System.Battle
{
   public class EnemyWave
   {
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var unitName:String = "";
      
      private var waveLevel:int = 1;
      
      private var waveTimerDelay:int = 120;
      
      private var waveDelayCounter:int = 120;
      
      private var MAX_UNIT:int = 25;
      
      private var GROUP:int = 90;
      
      public function EnemyWave(param1:*, param2:*)
      {
         super();
         this.mGF = param1;
         this.bSys = param2;
      }
      
      public function destroy() : *
      {
      }
      
      public function init(param1:String = "peon", param2:int = 1, param3:int = 1) : *
      {
         this.unitName = param1;
         this.waveLevel = param2;
         this.waveTimerDelay = param3 * 24;
         this.waveDelayCounter = this.waveTimerDelay * 1.5;
      }
      
      public function getTotalEnemyWave() : int
      {
         var _loc2_:* = undefined;
         var _loc1_:int = 0;
         var _loc3_:int = 0;
         var _loc4_:* = this.mGF.contUNIT.numChildren;
         _loc3_ = 0;
         while(_loc3_ < _loc4_)
         {
            _loc2_ = this.mGF.contUNIT.getChildAt(_loc3_);
            if(Boolean(_loc2_.isAlignmentAs("enemy")) && Boolean(_loc2_.isTypeAs("unit")) && _loc2_.getGroup() == this.GROUP)
            {
               _loc1_++;
               _loc2_.commandMove("enemy",this.GROUP,0);
            }
            _loc3_++;
         }
         return _loc1_;
      }
      
      private function waveSpawn() : *
      {
         this.waveDelayCounter = Math.max(this.waveDelayCounter - 1,0);
         if(this.waveDelayCounter <= 0)
         {
            this.waveDelayCounter = this.waveTimerDelay + Math.random() * 50;
            this.bSys.charMgr.createEnemyUnitWave(this.unitName,this.waveLevel,this.bSys.bgMgr.getRightBorder() + 100 + Math.random() * 100);
         }
      }
      
      public function update() : *
      {
         if(this.unitName == "")
         {
            return;
         }
         if(this.bSys.playerMgr.getStateControl() == "battle")
         {
            if(this.getTotalEnemyWave() < this.MAX_UNIT)
            {
               this.waveSpawn();
            }
         }
      }
   }
}

