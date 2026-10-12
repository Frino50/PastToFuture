package Game.Interface
{
   import Game.System.StatDef.*;
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   import flash.text.TextField;
   
   public class WorldMapFormationAcc extends MovieClip
   {
      
      public var btn_close:SimpleButton;
      
      public var unit_atktype:TextField;
      
      public var unit_strike:TextField;
      
      public var btn_remove:SimpleButton;
      
      public var unit:MovieClip;
      
      public var equip1:MovieClip;
      
      public var unit_spd:TextField;
      
      public var unit_magic:TextField;
      
      public var add_atk:TextField;
      
      public var btn_prev:SimpleButton;
      
      public var slot1:MovieClip;
      
      public var unit_name:TextField;
      
      public var unit_pierce:TextField;
      
      public var slot2:MovieClip;
      
      public var slot3:MovieClip;
      
      public var slot10:MovieClip;
      
      public var slot4:MovieClip;
      
      public var slot11:MovieClip;
      
      public var btn_next:SimpleButton;
      
      public var slot5:MovieClip;
      
      public var slot12:MovieClip;
      
      public var add_hp:TextField;
      
      public var add_spd:TextField;
      
      public var slot6:MovieClip;
      
      public var page:TextField;
      
      public var unit_hp:TextField;
      
      public var unit_info:TextField;
      
      public var slot7:MovieClip;
      
      public var btn_equip:SimpleButton;
      
      public var slot8:MovieClip;
      
      public var item_info:TextField;
      
      public var slot9:MovieClip;
      
      public var unit_atk:TextField;
      
      public var unit_slash:TextField;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var clipForm:*;
      
      private var unitID:int = 0;
      
      private var pageNum:int = 1;
      
      private var selectEquipNum:int = 0;
      
      private var selectEquipID:int = 0;
      
      private var selectSlotNum:int = 0;
      
      private var selectSlotID:int = 0;
      
      public function WorldMapFormationAcc()
      {
         super();
      }
      
      public function init(param1:*, param2:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.clipForm = param2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_close.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.btn_equip.addEventListener(MouseEvent.CLICK,this.equipClick,false,0,true);
         this.btn_remove.addEventListener(MouseEvent.CLICK,this.removeClick,false,0,true);
         this.btn_prev.addEventListener(MouseEvent.CLICK,this.prevClick,false,0,true);
         this.btn_next.addEventListener(MouseEvent.CLICK,this.nextClick,false,0,true);
         this.equip1.addEventListener(MouseEvent.CLICK,this.equip1Click,false,0,true);
         this.slot1.addEventListener(MouseEvent.CLICK,this.slot1Click,false,0,true);
         this.slot2.addEventListener(MouseEvent.CLICK,this.slot2Click,false,0,true);
         this.slot3.addEventListener(MouseEvent.CLICK,this.slot3Click,false,0,true);
         this.slot4.addEventListener(MouseEvent.CLICK,this.slot4Click,false,0,true);
         this.slot5.addEventListener(MouseEvent.CLICK,this.slot5Click,false,0,true);
         this.slot6.addEventListener(MouseEvent.CLICK,this.slot6Click,false,0,true);
         this.slot7.addEventListener(MouseEvent.CLICK,this.slot7Click,false,0,true);
         this.slot8.addEventListener(MouseEvent.CLICK,this.slot8Click,false,0,true);
         this.slot9.addEventListener(MouseEvent.CLICK,this.slot9Click,false,0,true);
         this.slot10.addEventListener(MouseEvent.CLICK,this.slot10Click,false,0,true);
         this.slot11.addEventListener(MouseEvent.CLICK,this.slot11Click,false,0,true);
         this.slot12.addEventListener(MouseEvent.CLICK,this.slot12Click,false,0,true);
         this.unitID = this.clipForm.getUnitSelected();
         this.pageNum = 1;
         this.updateView();
         trace("init formation acc ... ok !");
      }
      
      private function destroy() : *
      {
         this.btn_close.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.btn_equip.removeEventListener(MouseEvent.CLICK,this.equipClick);
         this.btn_remove.removeEventListener(MouseEvent.CLICK,this.removeClick);
         this.btn_prev.removeEventListener(MouseEvent.CLICK,this.prevClick);
         this.btn_next.removeEventListener(MouseEvent.CLICK,this.nextClick);
         this.equip1.removeEventListener(MouseEvent.CLICK,this.equip1Click);
         this.slot1.removeEventListener(MouseEvent.CLICK,this.slot1Click);
         this.slot2.removeEventListener(MouseEvent.CLICK,this.slot2Click);
         this.slot3.removeEventListener(MouseEvent.CLICK,this.slot3Click);
         this.slot4.removeEventListener(MouseEvent.CLICK,this.slot4Click);
         this.slot5.removeEventListener(MouseEvent.CLICK,this.slot5Click);
         this.slot6.removeEventListener(MouseEvent.CLICK,this.slot6Click);
         this.slot7.removeEventListener(MouseEvent.CLICK,this.slot7Click);
         this.slot8.removeEventListener(MouseEvent.CLICK,this.slot8Click);
         this.slot9.removeEventListener(MouseEvent.CLICK,this.slot9Click);
         this.slot10.removeEventListener(MouseEvent.CLICK,this.slot10Click);
         this.slot11.removeEventListener(MouseEvent.CLICK,this.slot11Click);
         this.slot12.removeEventListener(MouseEvent.CLICK,this.slot12Click);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         this.clipForm = null;
         trace("destroy formation acc ... ok !");
      }
      
      private function updateView() : *
      {
         this.unit.icon.gotoAndStop(this.unitID);
         this.unit.select.visible = false;
         this.unit.item.visible = false;
         this.unit.learn.visible = false;
         this.equip1.icon.visible = false;
         this.equip1.select.visible = false;
         this.equip1.buttonMode = false;
         var _loc1_:int = int(this.mGF.datMgr.unitGetValue(this.unitID,"item"));
         if(_loc1_ > 0)
         {
            this.equip1.icon.gotoAndStop(_loc1_);
            this.equip1.icon.visible = true;
            this.equip1.buttonMode = true;
         }
         if(this.selectEquipNum == 1)
         {
            this.equip1.select.visible = true;
         }
         var _loc2_:* = this.mGF.datMgr.getItemArray();
         this.itemSlotParsing(this.slot1,(this.pageNum - 1) * 12 + 1,int(_loc2_[(this.pageNum - 1) * 12 + 0]),this.selectSlotNum,1);
         this.itemSlotParsing(this.slot2,(this.pageNum - 1) * 12 + 2,int(_loc2_[(this.pageNum - 1) * 12 + 1]),this.selectSlotNum,2);
         this.itemSlotParsing(this.slot3,(this.pageNum - 1) * 12 + 3,int(_loc2_[(this.pageNum - 1) * 12 + 2]),this.selectSlotNum,3);
         this.itemSlotParsing(this.slot4,(this.pageNum - 1) * 12 + 4,int(_loc2_[(this.pageNum - 1) * 12 + 3]),this.selectSlotNum,4);
         this.itemSlotParsing(this.slot5,(this.pageNum - 1) * 12 + 5,int(_loc2_[(this.pageNum - 1) * 12 + 4]),this.selectSlotNum,5);
         this.itemSlotParsing(this.slot6,(this.pageNum - 1) * 12 + 6,int(_loc2_[(this.pageNum - 1) * 12 + 5]),this.selectSlotNum,6);
         this.itemSlotParsing(this.slot7,(this.pageNum - 1) * 12 + 7,int(_loc2_[(this.pageNum - 1) * 12 + 6]),this.selectSlotNum,7);
         this.itemSlotParsing(this.slot8,(this.pageNum - 1) * 12 + 8,int(_loc2_[(this.pageNum - 1) * 12 + 7]),this.selectSlotNum,8);
         this.itemSlotParsing(this.slot9,(this.pageNum - 1) * 12 + 9,int(_loc2_[(this.pageNum - 1) * 12 + 8]),this.selectSlotNum,9);
         this.itemSlotParsing(this.slot10,(this.pageNum - 1) * 12 + 10,int(_loc2_[(this.pageNum - 1) * 12 + 9]),this.selectSlotNum,10);
         this.itemSlotParsing(this.slot11,(this.pageNum - 1) * 12 + 11,int(_loc2_[(this.pageNum - 1) * 12 + 10]),this.selectSlotNum,11);
         this.itemSlotParsing(this.slot12,(this.pageNum - 1) * 12 + 12,int(_loc2_[(this.pageNum - 1) * 12 + 11]),this.selectSlotNum,12);
         this.page.htmlText = String("Page " + this.pageNum + " / " + "3");
         trace("page = " + this.pageNum);
         this.btn_equip.visible = false;
         this.btn_remove.visible = false;
         if(this.selectEquipNum > 0)
         {
            this.btn_remove.visible = true;
         }
         else if(this.selectSlotNum > 0)
         {
            this.btn_equip.visible = true;
         }
         var _loc3_:* = new CharTotalStat(this.unitID);
         _loc3_.unlockAbilityPlayer(this.mGF.datMgr);
         var _loc4_:* = new CharItemStat(_loc1_);
         var _loc5_:* = new CharItemStat(this.selectSlotID);
         var _loc6_:* = new CharAbilityStat(_loc4_.ability_id);
         var _loc7_:* = new CharAbilityStat(_loc5_.ability_id);
         trace("item 1 " + _loc4_.name_id + " x " + _loc4_.ability_id + " x " + _loc4_.ability_name_id);
         trace("item 2 " + _loc5_.name_id + " x " + _loc5_.ability_id + " x " + _loc5_.ability_name_id);
         this.unit_name.htmlText = String(_loc3_.name_str);
         this.unit_hp.htmlText = String(_loc3_.health);
         this.unit_atk.htmlText = String(_loc3_.attack);
         this.unit_atktype.htmlText = String(_loc3_.attack_type);
         this.unit_spd.htmlText = String(_loc3_.pop);
         this.unit_info.htmlText = String(_loc4_.name_str + "\n" + _loc4_.desc);
         this.item_info.htmlText = String(_loc5_.name_str + ". " + _loc5_.desc);
         if(_loc5_.name_str == "")
         {
            this.item_info.htmlText = String("");
         }
         var _loc8_:int = int(_loc3_.getTotalATK());
         var _loc9_:int = int(_loc3_.getTotalHP());
         var _loc10_:int = int(_loc9_ * _loc7_.health_boost - _loc9_ * _loc6_.health_boost);
         var _loc11_:int = int(_loc8_ * _loc7_.damage_mult - _loc8_ * _loc6_.damage_mult);
         var _loc12_:int = int(_loc7_.pop - _loc6_.pop);
         this.add_hp.htmlText = String("");
         this.add_atk.htmlText = String("");
         this.add_spd.htmlText = String("");
         if(_loc10_ != 0)
         {
            this.add_hp.htmlText = String(_loc10_);
            if(_loc10_ > 0)
            {
               this.add_hp.htmlText = String("+" + _loc10_);
            }
         }
         if(_loc11_ != 0)
         {
            this.add_atk.htmlText = String(_loc11_);
            if(_loc11_ > 0)
            {
               this.add_atk.htmlText = String("+" + _loc11_);
            }
            trace("A AT " + _loc11_);
         }
         if(_loc12_ != 0)
         {
            this.add_spd.htmlText = String(_loc12_);
            if(_loc12_ > 0)
            {
               this.add_spd.htmlText = String("+" + _loc12_);
            }
         }
         if(this.selectEquipID == 0 && this.selectSlotID == 0)
         {
            this.add_hp.htmlText = String("");
            this.add_atk.htmlText = String("");
            this.add_spd.htmlText = String("");
            this.item_info.htmlText = String("");
         }
         this.unit_strike.htmlText = String(_loc3_.getResistanceStr(_loc3_.resist_strike));
         this.unit_slash.htmlText = String(_loc3_.getResistanceStr(_loc3_.resist_slash));
         this.unit_pierce.htmlText = String(_loc3_.getResistanceStr(_loc3_.resist_pierce));
         this.unit_magic.htmlText = String(_loc3_.getResistanceStr(_loc3_.resist_magic));
      }
      
      private function itemSlotParsing(param1:*, param2:int = 0, param3:int = 0, param4:int = 0, param5:int = 0) : *
      {
         param1.buttonMode = false;
         param1.icon.visible = false;
         param1.icon.alpha = 1;
         param1.select.visible = false;
         param1.total.htmlText = String("");
         if(param3 == 1)
         {
            param1.icon.visible = true;
            param1.icon.alpha = 0.3;
            param1.icon.gotoAndStop(param2);
            param1.total.htmlText = String(this.mGF.datMgr.itemGetValue(param2) - 1);
         }
         if(param3 > 1)
         {
            param1.buttonMode = true;
            param1.icon.visible = true;
            param1.icon.alpha = 1;
            param1.icon.gotoAndStop(param2);
            param1.total.htmlText = String(this.mGF.datMgr.itemGetValue(param2) - 1);
            if(param4 > 0)
            {
               if(param4 == param5)
               {
                  param1.select.visible = true;
               }
            }
         }
      }
      
      private function selectEQUIP(param1:*) : *
      {
         var _loc2_:int = int(this.mGF.datMgr.unitGetValue(this.unitID,"item"));
         this.selectEquipID = 0;
         this.selectEquipNum = 0;
         param1.select.visible = false;
         if(_loc2_ > 0)
         {
            param1.visible = true;
            this.selectEquipID = _loc2_;
            this.selectEquipNum = 1;
            this.selectSlotNum = 0;
            this.selectSlotID = 0;
         }
         this.updateView();
      }
      
      public function selectSLOT(param1:*, param2:int = 0) : *
      {
         this.selectSlotNum = 0;
         var _loc3_:int = int(param1.icon.currentFrame);
         if(this.mGF.datMgr.itemGetValue(_loc3_) > 1)
         {
            this.selectSlotNum = param2;
            this.selectSlotID = _loc3_;
            this.selectEquipID = 0;
            this.selectEquipNum = 0;
         }
         this.updateView();
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.clipForm.updateView();
         this.destroy();
      }
      
      private function equipClick(param1:MouseEvent) : void
      {
         var _loc2_:int = 0;
         var _loc3_:int = 0;
         if(this.selectSlotNum > 0)
         {
            _loc2_ = 0;
            _loc3_ = int(this.mGF.datMgr.unitGetValue(this.unitID,"item"));
            if(_loc3_ > 0)
            {
               this.mGF.datMgr.unitSetValue(this.unitID,"item",0);
               _loc2_ = int(this.mGF.datMgr.itemGetValue(_loc3_));
               _loc2_ = Math.min(Math.max(_loc2_ + 1,0),99);
               this.mGF.datMgr.itemSetValue(_loc3_,_loc2_);
            }
            _loc2_ = int(this.mGF.datMgr.itemGetValue(this.selectSlotID));
            _loc2_ = Math.min(Math.max(_loc2_ - 1,0),99);
            this.mGF.datMgr.itemSetValue(this.selectSlotID,_loc2_);
            trace("item total = " + _loc2_);
            this.mGF.datMgr.unitSetValue(this.unitID,"item",this.selectSlotID);
            this.selectSlotNum = 0;
            this.selectSlotID = 0;
         }
         this.updateView();
      }
      
      private function removeClick(param1:MouseEvent) : void
      {
         var _loc2_:int = 0;
         if(this.selectEquipNum > 0)
         {
            if(this.selectEquipID > 0)
            {
               this.mGF.datMgr.unitSetValue(this.unitID,"item",0);
               _loc2_ = int(this.mGF.datMgr.itemGetValue(this.selectEquipID));
               _loc2_ = Math.min(Math.max(_loc2_ + 1,0),99);
               this.mGF.datMgr.itemSetValue(this.selectEquipID,_loc2_);
            }
            this.selectEquipNum = 0;
            this.selectEquipID = 0;
         }
         this.updateView();
      }
      
      private function prevClick(param1:MouseEvent) : void
      {
         --this.pageNum;
         if(this.pageNum < 1)
         {
            this.pageNum = 3;
         }
         this.selectSlotNum = 0;
         this.selectSlotID = 0;
         this.updateView();
      }
      
      private function nextClick(param1:MouseEvent) : void
      {
         this.pageNum += 1;
         if(this.pageNum > 3)
         {
            this.pageNum = 1;
         }
         this.selectSlotNum = 0;
         this.selectSlotID = 0;
         this.updateView();
      }
      
      private function equip1Click(param1:MouseEvent) : void
      {
         this.selectEQUIP(this.equip1);
      }
      
      private function slot1Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot1,1);
      }
      
      private function slot2Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot2,2);
      }
      
      private function slot3Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot3,3);
      }
      
      private function slot4Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot4,4);
      }
      
      private function slot5Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot5,5);
      }
      
      private function slot6Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot6,6);
      }
      
      private function slot7Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot7,7);
      }
      
      private function slot8Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot8,8);
      }
      
      private function slot9Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot9,9);
      }
      
      private function slot10Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot10,10);
      }
      
      private function slot11Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot11,11);
      }
      
      private function slot12Click(param1:MouseEvent) : void
      {
         this.selectSLOT(this.slot12,12);
      }
   }
}

